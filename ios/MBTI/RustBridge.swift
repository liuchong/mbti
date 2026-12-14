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

    @discardableResult
    static func syncEntitlement(
        provider: String,
        planCode: String,
        productId: String,
        receiptRef: String,
        purchasedAt: Int64,
        expiresAt: Int64?,
        autoRenew: Bool
    ) -> Int32 {
        provider.withCString { pPtr in
            planCode.withCString { planPtr in
                productId.withCString { prodPtr in
                    receiptRef.withCString { recPtr in
                        mbti_sync_entitlement(
                            pPtr,
                            planPtr,
                            prodPtr,
                            recPtr,
                            purchasedAt,
                            expiresAt ?? 0,
                            autoRenew ? 1 : 0
                        )
                    }
                }
            }
        }
    }

    @discardableResult
    static func clearStoreEntitlement(provider: String, reason: String) -> Int32 {
        provider.withCString { pPtr in
            reason.withCString { rPtr in
                mbti_clear_store_entitlement(pPtr, rPtr)
            }
        }
    }
}
