import Foundation
import StoreKit
import UIKit

@available(iOS 16.0, *)
final class StoreKitBillingManager {
    static let shared = StoreKitBillingManager()

    static let annualProductId = "com.liuchong.mbti.pro.annual"
    static let lifetimeProductId = "com.liuchong.mbti.pro.lifetime"

    enum PurchaseOutcome {
        case activated
        case cancelled
        case pending
        case failed
    }

    private var updatesTask: Task<Void, Never>?
    private var productsById: [String: Product] = [:]

    private init() {}

    func startAndSync() {
        if updatesTask == nil {
            updatesTask = Task.detached { [weak self] in
                for await verification in Transaction.updates {
                    guard let self else { continue }
                    if case .verified(let transaction) = verification {
                        await self.syncFromCurrentEntitlements()
                        await transaction.finish()
                    }
                }
            }
        }
        Task.detached { [weak self] in
            guard let self else { return }
            _ = try? await self.loadProducts()
            await self.syncFromCurrentEntitlements()
        }
    }

    func loadProducts() async throws -> [String: Product] {
        if !productsById.isEmpty {
            return productsById
        }
        let ids = [Self.annualProductId, Self.lifetimeProductId]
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
        if let annual = map[Self.annualProductId] {
            out["pro_annual"] = annual.displayPrice
        }
        if let lifetime = map[Self.lifetimeProductId] {
            out["pro_lifetime"] = lifetime.displayPrice
        }
        return out
    }

    func purchase(planCode: String) async -> PurchaseOutcome {
        let productId = planCode == "pro_annual" ? Self.annualProductId : Self.lifetimeProductId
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
                await syncFromCurrentEntitlements()
                await transaction.finish()
                return .activated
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

    func restorePurchases() async -> Bool {
        do {
            try await AppStore.sync()
        } catch {
            return false
        }
        return await syncFromCurrentEntitlements()
    }

    @MainActor
    func manageSubscriptions(in scene: UIWindowScene?) async {
        guard let scene else { return }
        try? await AppStore.showManageSubscriptions(in: scene)
    }

    @discardableResult
    func syncFromCurrentEntitlements() async -> Bool {
        let now = Date()
        var lifetimeTx: Transaction?
        var annualTx: Transaction?

        for await verification in Transaction.currentEntitlements {
            guard case .verified(let transaction) = verification else { continue }
            if transaction.revocationDate != nil {
                continue
            }
            if let exp = transaction.expirationDate, exp <= now {
                continue
            }
            if transaction.productID == Self.lifetimeProductId {
                lifetimeTx = transaction
                break
            }
            if transaction.productID == Self.annualProductId {
                if let current = annualTx {
                    let curExp = current.expirationDate ?? .distantPast
                    let newExp = transaction.expirationDate ?? .distantPast
                    if newExp > curExp {
                        annualTx = transaction
                    }
                } else {
                    annualTx = transaction
                }
            }
        }

        if let tx = lifetimeTx {
            RustBridge.syncEntitlement(
                provider: "appstore",
                planCode: "pro_lifetime",
                productId: tx.productID,
                receiptRef: String(tx.originalID),
                purchasedAt: Int64(tx.purchaseDate.timeIntervalSince1970),
                expiresAt: nil,
                autoRenew: false
            )
            return true
        }

        if let tx = annualTx {
            let expSecs = tx.expirationDate.map { Int64($0.timeIntervalSince1970) }
            RustBridge.syncEntitlement(
                provider: "appstore",
                planCode: "pro_annual",
                productId: tx.productID,
                receiptRef: String(tx.originalID),
                purchasedAt: Int64(tx.purchaseDate.timeIntervalSince1970),
                expiresAt: expSecs,
                autoRenew: true
            )
            return true
        }

        RustBridge.clearStoreEntitlement(
            provider: "appstore",
            reason: "App Store 当前无有效权益"
        )
        return false
    }
}
