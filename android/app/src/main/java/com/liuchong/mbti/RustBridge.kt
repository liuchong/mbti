package com.liuchong.mbti

object RustBridge {
    init {
        System.loadLibrary("mbti")
    }

    external fun startServer(dataDirectory: String): Int
    external fun stopServer()
    external fun verifyPdfExport(): Int
    external fun syncEntitlement(
        provider: String,
        planCode: String,
        productId: String,
        receiptRef: String,
        purchasedAt: Long,
        expiresAt: Long,
        autoRenew: Boolean
    ): Int

    external fun clearStoreEntitlement(provider: String, reason: String): Int
}
