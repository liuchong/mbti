import Foundation

enum RustBridge {
    static func startServer(dataDirectory: String, cloudBaseUrl: String?) -> Int32 {
        dataDirectory.withCString { dataPtr in
            if let cloudBaseUrl, !cloudBaseUrl.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                return cloudBaseUrl.withCString { cloudPtr in
                    mbti_start_server(dataPtr, cloudPtr)
                }
            }
            return mbti_start_server(dataPtr, nil)
        }
    }

    static func stopServer() {
        mbti_stop_server()
    }

    @discardableResult
    static func syncNow() -> Int32 {
        mbti_sync_now()
    }

    static func hasCloudSession() -> Bool {
        mbti_has_cloud_session() == 1
    }

    @discardableResult
    static func clearCloudSession() -> Int32 {
        mbti_clear_cloud_session()
    }

    @discardableResult
    static func submitAppleTransaction(jws: String) -> Int32 {
        jws.withCString { pointer in
            mbti_submit_apple_tx(pointer)
        }
    }
}
