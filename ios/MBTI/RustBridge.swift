import Foundation

enum RustBridge {
    static func startServer(dataDirectory: String) -> Int32 {
        dataDirectory.withCString { pointer in
            mbti_start_server(pointer)
        }
    }

    static func stopServer() {
        mbti_stop_server()
    }
}
