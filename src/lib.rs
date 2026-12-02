pub mod account_store;
mod app_css;
pub mod app_ui;
pub mod assessment;
pub mod content;
pub mod entitlement;
pub mod export;
pub mod server;
pub mod ui_charts;
mod web_css;
pub mod web_ui;

pub use server::{
    account_repository, run_desktop_server, set_data_root, start_embedded_server,
    start_ephemeral_test_server,
};

pub(crate) mod c_bridge {
    use super::start_embedded_server;
    use std::ffi::CStr;
    use std::os::raw::{c_char, c_int};
    use std::path::PathBuf;

    #[no_mangle]
    pub extern "C" fn mbti_start_server(data_dir: *const c_char) -> c_int {
        std::panic::catch_unwind(|| {
            if data_dir.is_null() {
                return -1;
            }
            let Ok(data_dir) = (unsafe { CStr::from_ptr(data_dir) }).to_str() else {
                return -1;
            };
            match start_embedded_server(PathBuf::from(data_dir)) {
                Ok(port) => c_int::from(port),
                Err(_) => -2,
            }
        })
        .unwrap_or(-3)
    }

    #[no_mangle]
    pub extern "C" fn mbti_stop_server() {
        // iOS and Android own the process lifetime. The embedded listener stays
        // up across view reconstruction and is released with the process.
    }
}

#[cfg(target_os = "android")]
mod android_bridge {
    use super::export::build_pdf;
    use super::start_embedded_server;
    use jni::objects::{JClass, JString};
    use jni::sys::jint;
    use jni::JNIEnv;
    use std::path::PathBuf;

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_startServer(
        mut env: JNIEnv<'_>,
        _class: JClass<'_>,
        data_dir: JString<'_>,
    ) -> jint {
        let data_dir = match env.get_string(&data_dir) {
            Ok(value) => String::from(value),
            Err(_) => return -1,
        };
        match start_embedded_server(PathBuf::from(data_dir)) {
            Ok(port) => jint::from(port),
            Err(_) => -2,
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_liuchong_mbti_RustBridge_stopServer(
        _env: JNIEnv<'_>,
        _class: JClass<'_>,
    ) {
        // Android owns the process lifetime. Activity recreation intentionally keeps
        // the embedded server alive; process teardown releases the listener.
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
}
