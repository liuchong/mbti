pub mod account_store;
mod app_css;
pub mod app_ui;
pub mod assessment;
#[cfg(feature = "cloud-server")]
pub mod auth;
pub mod billing;
#[cfg(feature = "cloud-server")]
pub mod cloud_store;
#[cfg(feature = "client-sync")]
pub mod cloud_sync;
pub mod content;
pub mod entitlement;
pub mod export;
pub mod license;
#[cfg(feature = "cloud-server")]
pub mod payment;
pub mod pwa;
pub mod server;
pub mod ui_charts;
mod web_css;
pub mod web_ui;

pub use server::{
    account_repository, run_desktop_server, set_data_root, start_embedded_server,
    start_embedded_server_with_cloud, start_ephemeral_test_server,
    start_ephemeral_test_server_with_config,
};

pub(crate) mod c_bridge {
    use super::server::{
        clear_cloud_session_local, has_cloud_session_local, submit_apple_tx_local, sync_cloud_local,
    };
    use super::start_embedded_server_with_cloud;
    use std::ffi::CStr;
    use std::os::raw::{c_char, c_int};
    use std::path::PathBuf;

    unsafe fn cstr_to_string(ptr: *const c_char) -> Option<String> {
        if ptr.is_null() {
            return None;
        }
        CStr::from_ptr(ptr).to_str().ok().map(str::to_string)
    }

    #[no_mangle]
    pub extern "C" fn mbti_start_server(
        data_dir: *const c_char,
        cloud_base_url: *const c_char,
    ) -> c_int {
        std::panic::catch_unwind(|| {
            let Some(data_dir) = (unsafe { cstr_to_string(data_dir) }) else {
                return -1;
            };
            let cloud = unsafe { cstr_to_string(cloud_base_url) }.filter(|s| !s.trim().is_empty());
            match start_embedded_server_with_cloud(PathBuf::from(data_dir), cloud) {
                Ok(port) => c_int::from(port),
                Err(_) => -2,
            }
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_stop_server() {
        // iOS and Android own the process lifetime.
    }

    #[no_mangle]
    pub extern "C" fn mbti_sync_now() -> c_int {
        std::panic::catch_unwind(|| match sync_cloud_local() {
            Ok(()) => 0,
            Err(code) => code,
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_has_cloud_session() -> c_int {
        std::panic::catch_unwind(|| if has_cloud_session_local() { 1 } else { 0 }).unwrap_or(0)
    }

    #[no_mangle]
    pub extern "C" fn mbti_clear_cloud_session() -> c_int {
        std::panic::catch_unwind(|| match clear_cloud_session_local() {
            Ok(()) => 0,
            Err(_) => -2,
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_submit_apple_tx(jws: *const c_char) -> c_int {
        std::panic::catch_unwind(|| {
            let Some(jws_str) = (unsafe { cstr_to_string(jws) }) else {
                return -1;
            };
            match submit_apple_tx_local(&jws_str) {
                Ok(()) => 0,
                Err(code) => code,
            }
        })
        .unwrap_or(-3)
    }
}

#[cfg(target_os = "android")]
mod android_bridge {
    use super::export::build_pdf;
    use super::server::{clear_cloud_session_local, has_cloud_session_local, sync_cloud_local};
    use super::start_embedded_server_with_cloud;
    use jni::objects::{JClass, JString};
    use jni::sys::jint;
    use jni::JNIEnv;
    use std::path::PathBuf;

    fn jstring_to_string(env: &mut JNIEnv<'_>, value: &JString<'_>) -> Option<String> {
        env.get_string(value).ok().map(String::from)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_startServer(
        mut env: JNIEnv<'_>,
        _class: JClass<'_>,
        data_dir: JString<'_>,
        cloud_base_url: JString<'_>,
    ) -> jint {
        let Some(data_dir) = jstring_to_string(&mut env, &data_dir) else {
            return -1;
        };
        let cloud = jstring_to_string(&mut env, &cloud_base_url).filter(|s| !s.trim().is_empty());
        match start_embedded_server_with_cloud(PathBuf::from(data_dir), cloud) {
            Ok(port) => jint::from(port),
            Err(_) => -2,
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_stopServer(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) {
        // Android owns the process lifetime.
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_verifyPdfExport(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) -> jint {
        std::panic::catch_unwind(|| {
            let lines = vec![
                "MBTI Android PDF 验证".to_string(),
                "INTP · 逻辑学家".to_string(),
                "职业、学习、爱情、生活、交友与个人成长".to_string(),
            ];
            build_pdf(&lines).len().try_into().unwrap_or(jint::MAX)
        })
        .unwrap_or(-1)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_syncNow(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) -> jint {
        std::panic::catch_unwind(|| match sync_cloud_local() {
            Ok(()) => 0,
            Err(code) => code,
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_hasCloudSession(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) -> jint {
        std::panic::catch_unwind(|| if has_cloud_session_local() { 1 } else { 0 }).unwrap_or(0)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_clearCloudSession(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) -> jint {
        std::panic::catch_unwind(|| match clear_cloud_session_local() {
            Ok(()) => 0,
            Err(_) => -2,
        })
        .unwrap_or(-3)
    }
}
