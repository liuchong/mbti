import Foundation
import StoreKit

@available(iOS 16.0, *)
final class StoreKitBillingManager {
    static let shared = StoreKitBillingManager()

    static let pass30dProductId = "com.liuchong.mbti.pass.30d"
    static let pass365dProductId = "com.liuchong.mbti.pass.365d"

    enum PurchaseOutcome {
        case activated
        case needLogin
        case conflict
        case cancelled
        case pending
        case failed
    }

    private var updatesTask: Task<Void, Never>?
    private var productsById: [String: Product] = [:]

    private init() {}

    func startObservingUpdates() {
        if updatesTask == nil {
            updatesTask = Task.detached { [weak self] in
                for await verification in Transaction.updates {
                    guard self != nil else { continue }
                    if case .verified(let transaction) = verification {
                        if RustBridge.hasCloudSession() {
                            let rc = RustBridge.submitAppleTransaction(jws: verification.jwsRepresentation)
                            if rc == 0 {
                                await transaction.finish()
                            }
                        }
                    }
                }
            }
        }
        Task.detached { [weak self] in
            guard let self else { return }
            _ = try? await self.loadProducts()
            if RustBridge.hasCloudSession() {
                await self.submitUnfinishedTransactions()
            }
        }
    }

    func loadProducts() async throws -> [String: Product] {
        if !productsById.isEmpty {
            return productsById
        }
        let ids = [Self.pass30dProductId, Self.pass365dProductId]
        let products = try await Product.products(for: ids)
        var map: [String: Product] = [:]
        for product in products {
            map[product.id] = product
        }
        productsById = map
        return map
    }

    func localizedPrices() async -> [String: String] {
        guard let map = try? await loadProducts() else { return [:] }
        var out: [String: String] = [:]
        if let p30 = map[Self.pass30dProductId] {
            out["pass_30d"] = p30.displayPrice
        }
        if let p365 = map[Self.pass365dProductId] {
            out["pass_365d"] = p365.displayPrice
        }
        return out
    }

    func purchase(sku: String) async -> PurchaseOutcome {
        guard RustBridge.hasCloudSession() else {
            return .needLogin
        }
        let productId = sku == "pass_365d" ? Self.pass365dProductId : Self.pass30dProductId
        do {
            let map = try await loadProducts()
            guard let product = map[productId] else {
                return .failed
            }
            let result = try await product.purchase()
            switch result {
            case .success(let verification):
                guard case .verified(let transaction) = verification else {
                    return .failed
                }
                let rc = RustBridge.submitAppleTransaction(jws: verification.jwsRepresentation)
                switch rc {
                case 0:
                    await transaction.finish()
                    return .activated
                case -4:
                    return .needLogin
                case -5:
                    return .conflict
                default:
                    return .failed
                }
            case .userCancelled:
                return .cancelled
            case .pending:
                return .pending
            @unknown default:
                return .failed
            }
        } catch {
            return .failed
        }
    }

    @discardableResult
    func submitUnfinishedTransactions() async -> Bool {
        guard RustBridge.hasCloudSession() else {
            return false
        }
        var claimedAny = false
        for await verification in Transaction.unfinished {
            guard case .verified(let transaction) = verification else { continue }
            guard transaction.productID == Self.pass30dProductId ||
                transaction.productID == Self.pass365dProductId
            else { continue }
            let rc = RustBridge.submitAppleTransaction(jws: verification.jwsRepresentation)
            if rc == 0 {
                await transaction.finish()
                claimedAny = true
            }
        }
        return claimedAny
    }

    func restorePurchases() async -> Bool {
        guard RustBridge.hasCloudSession() else {
            return false
        }
        try? await AppStore.sync()
        _ = await submitUnfinishedTransactions()
        return RustBridge.syncNow() == 0
    }
}
