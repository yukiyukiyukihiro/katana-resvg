// Copyright 2020 the Resvg Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use com::production::registration::{
    class_inproc_key_path, class_key_path, dll_register_server, dll_unregister_server,
    get_dll_file_path, RegistryKeyInfo,
};
use com::production::Class;
use com::sys::{CLASS_E_CLASSNOTAVAILABLE, CLSID, E_POINTER, HRESULT, IID, SELFREG_E_CLASS};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::Once;
use thumbnail_provider::{ThumbnailProvider, CLSID_THUMBNAIL_PROVIDER_CLASS as PROVIDER};

mod error;
mod interfaces;
mod thumbnail_provider;
mod utils;

const WINLOG_SOURCE: &str = "reSVG Thumbnailer";
static MODULE: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

#[no_mangle]
extern "system" fn DllMain(module: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    const DLL_PROCESS_ATTACH: u32 = 1;
    if reason == DLL_PROCESS_ATTACH {
        MODULE.store(module, Ordering::Release);
    }
    1
}

#[no_mangle]
unsafe extern "system" fn DllGetClassObject(
    class_id: *const CLSID,
    iid: *const IID,
    result: *mut *mut c_void,
) -> HRESULT {
    if result.is_null() {
        return E_POINTER;
    }
    *result = ptr::null_mut();
    if class_id.is_null() || iid.is_null() {
        return E_POINTER;
    }
    if *class_id != PROVIDER {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    static LOG: Once = Once::new();
    LOG.call_once(|| {
        if let Err(error) = winlog::init(WINLOG_SOURCE) {
            log::warn!("Event log initialization failed: {error}");
        }
    });
    let factory = <ThumbnailProvider as Class>::Factory::allocate();
    factory.QueryInterface(iid, result)
}

fn registry_keys(path: &str) -> Vec<RegistryKeyInfo> {
    vec![
        RegistryKeyInfo::new(&class_key_path(PROVIDER), "", "ThumbnailProvider"),
        RegistryKeyInfo::new(&class_inproc_key_path(PROVIDER), "", path),
        RegistryKeyInfo::new(
            ".SVG\\shellex\\{E357FCCD-A995-4576-B01F-234630154E96}",
            "",
            &format!("{{{PROVIDER}}}"),
        ),
    ]
}

#[no_mangle]
extern "system" fn DllRegisterServer() -> HRESULT {
    let module = MODULE.load(Ordering::Acquire);
    if module.is_null() {
        return SELFREG_E_CLASS;
    }
    // 登録を実行するホストではなく、DLL自身の場所を登録する。
    let path = unsafe { get_dll_file_path(module) };
    if path.is_empty() || winlog::try_register(WINLOG_SOURCE).is_err() {
        return SELFREG_E_CLASS;
    }
    dll_register_server(&mut registry_keys(&path))
}

#[no_mangle]
extern "system" fn DllUnregisterServer() -> HRESULT {
    if winlog::try_deregister(WINLOG_SOURCE).is_err() {
        return SELFREG_E_CLASS;
    }
    dll_unregister_server(&mut registry_keys(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interfaces::{IInitializeWithStream, IThumbnailProvider};
    use com::interfaces::IClassFactory;
    use com::Interface;

    #[test]
    fn factory_exposes_both_shell_interfaces() {
        let mut factory: Option<IClassFactory> = None;
        let out = ptr::addr_of_mut!(factory).cast();
        let hr = unsafe { DllGetClassObject(&PROVIDER, &IClassFactory::IID, out) };
        assert_eq!(hr, com::sys::S_OK);
        let provider = factory
            .unwrap()
            .create_instance::<IThumbnailProvider>()
            .unwrap();
        assert!(provider
            .query_interface::<IInitializeWithStream>()
            .is_some());
        assert_eq!(
            PROVIDER.to_string().to_uppercase(),
            "4432C229-DFD0-4B18-8C4D-F58932AF6105"
        );
    }

    #[test]
    fn unrelated_classes_never_return_a_factory() {
        let mut out = ptr::null_mut();
        let hr = unsafe { DllGetClassObject(&IClassFactory::IID, &IClassFactory::IID, &mut out) };
        assert_eq!(hr, CLASS_E_CLASSNOTAVAILABLE);
        assert!(out.is_null());
    }
}
