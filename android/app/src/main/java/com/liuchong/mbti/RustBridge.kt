package com.liuchong.mbti

object RustBridge {
    init {
        System.loadLibrary("mbti")
    }

    external fun startServer(dataDirectory: String, cloudBaseUrl: String): Int
    external fun stopServer()
    external fun verifyPdfExport(): Int
    external fun syncNow(): Int
    external fun hasCloudSession(): Int
    external fun clearCloudSession(): Int
}
