package com.liuchong.mbti

object RustBridge {
    init {
        System.loadLibrary("mbti")
    }

    external fun startServer(dataDirectory: String): Int
    external fun stopServer()
    external fun verifyPdfExport(): Int
}
