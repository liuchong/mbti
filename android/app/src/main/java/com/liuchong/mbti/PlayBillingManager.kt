package com.liuchong.mbti

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import com.android.billingclient.api.AcknowledgePurchaseParams
import com.android.billingclient.api.BillingClient
import com.android.billingclient.api.BillingClientStateListener
import com.android.billingclient.api.BillingFlowParams
import com.android.billingclient.api.BillingResult
import com.android.billingclient.api.PendingPurchasesParams
import com.android.billingclient.api.ProductDetails
import com.android.billingclient.api.Purchase
import com.android.billingclient.api.PurchasesUpdatedListener
import com.android.billingclient.api.QueryProductDetailsParams
import com.android.billingclient.api.QueryPurchasesParams
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicBoolean

internal class PlayBillingManager(
    context: Context,
    private val onBillingNotice: (String) -> Unit
) : PurchasesUpdatedListener {

    companion object {
        const val PRODUCT_ID_ANNUAL = "com.liuchong.mbti.pro.annual"
        const val PRODUCT_ID_LIFETIME = "com.liuchong.mbti.pro.lifetime"
        private const val ONE_YEAR_SECS = 365L * 86_400L
    }

    private val appContext = context.applicationContext
    private val productDetails = ConcurrentHashMap<String, ProductDetails>()
    private val connecting = AtomicBoolean(false)

    @Volatile
    var isPlayAvailable: Boolean = false
        private set

    private val billingClient: BillingClient = BillingClient.newBuilder(appContext)
        .setListener(this)
        .enablePendingPurchases(
            PendingPurchasesParams.newBuilder()
                .enableOneTimeProducts()
                .enablePrepaidPlans()
                .build()
        )
        .build()

    fun start() {
        ensureConnected {
            queryCatalog()
            syncExistingPurchases(notifyNotice = false)
        }
    }

    fun localizedPrices(): Map<String, String> {
        val out = mutableMapOf<String, String>()
        productDetails[PRODUCT_ID_ANNUAL]?.subscriptionOfferDetails
            ?.firstOrNull()
            ?.pricingPhases
            ?.pricingPhaseList
            ?.firstOrNull()
            ?.formattedPrice
            ?.let { out["pro_annual"] = it }
        productDetails[PRODUCT_ID_LIFETIME]?.oneTimePurchaseOfferDetails
            ?.formattedPrice
            ?.let { out["pro_lifetime"] = it }
        return out
    }

    fun launchPurchase(activity: Activity, planCode: String) {
        val productId = if (planCode == "pro_annual") PRODUCT_ID_ANNUAL else PRODUCT_ID_LIFETIME
        val productType = if (planCode == "pro_annual") {
            BillingClient.ProductType.SUBS
        } else {
            BillingClient.ProductType.INAPP
        }

        ensureConnected {
            if (!isPlayAvailable) {
                onBillingNotice("billing_unavailable")
                return@ensureConnected
            }
            val cached = productDetails[productId]
            if (cached != null) {
                activity.runOnUiThread { startBillingFlow(activity, cached) }
            } else {
                querySingleProduct(productId, productType) { loaded ->
                    if (loaded == null) {
                        onBillingNotice("billing_error")
                    } else {
                        activity.runOnUiThread { startBillingFlow(activity, loaded) }
                    }
                }
            }
        }
    }

    fun restorePurchases() {
        ensureConnected {
            if (!isPlayAvailable) {
                onBillingNotice("billing_unavailable")
                return@ensureConnected
            }
            syncExistingPurchases(notifyNotice = true)
        }
    }

    fun openManageSubscriptions(activity: Activity) {
        val url = "https://play.google.com/store/account/subscriptions?package=${appContext.packageName}"
        runCatching {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        }
    }

    fun destroy() {
        if (billingClient.isReady) {
            billingClient.endConnection()
        }
    }

    override fun onPurchasesUpdated(
        billingResult: BillingResult,
        purchases: MutableList<Purchase>?
    ) {
        when (billingResult.responseCode) {
            BillingClient.BillingResponseCode.OK -> {
                if (purchases.isNullOrEmpty()) {
                    onBillingNotice("restored_free")
                    return
                }
                var pendingSeen = false
                var purchasedApplied = false
                for (purchase in purchases) {
                    when (purchase.purchaseState) {
                        Purchase.PurchaseState.PURCHASED -> {
                            acknowledgeAndSyncPurchase(purchase)
                            purchasedApplied = true
                        }
                        Purchase.PurchaseState.PENDING -> pendingSeen = true
                    }
                }
                when {
                    purchasedApplied -> onBillingNotice("activated")
                    pendingSeen -> onBillingNotice("billing_pending")
                    else -> onBillingNotice("billing_error")
                }
            }
            BillingClient.BillingResponseCode.USER_CANCELED -> onBillingNotice("billing_cancelled")
            BillingClient.BillingResponseCode.ITEM_ALREADY_OWNED -> syncExistingPurchases(notifyNotice = true)
            else -> onBillingNotice("billing_error")
        }
    }

    private fun ensureConnected(onReady: () -> Unit) {
        if (billingClient.isReady) {
            isPlayAvailable = true
            onReady()
            return
        }
        if (!connecting.compareAndSet(false, true)) {
            return
        }
        billingClient.startConnection(object : BillingClientStateListener {
            override fun onBillingSetupFinished(result: BillingResult) {
                connecting.set(false)
                isPlayAvailable = result.responseCode == BillingClient.BillingResponseCode.OK
                if (isPlayAvailable) {
                    onReady()
                }
            }

            override fun onBillingServiceDisconnected() {
                connecting.set(false)
                isPlayAvailable = false
            }
        })
    }

    private fun queryCatalog() {
        querySingleProduct(PRODUCT_ID_ANNUAL, BillingClient.ProductType.SUBS) {}
        querySingleProduct(PRODUCT_ID_LIFETIME, BillingClient.ProductType.INAPP) {}
    }

    private fun querySingleProduct(
        productId: String,
        productType: String,
        onDone: (ProductDetails?) -> Unit
    ) {
        val params = QueryProductDetailsParams.newBuilder()
            .setProductList(
                listOf(
                    QueryProductDetailsParams.Product.newBuilder()
                        .setProductId(productId)
                        .setProductType(productType)
                        .build()
                )
            )
            .build()
        billingClient.queryProductDetailsAsync(params) { result, detailsList ->
            if (result.responseCode == BillingClient.BillingResponseCode.OK) {
                val found = detailsList.firstOrNull()
                if (found != null) {
                    productDetails[productId] = found
                }
                onDone(found)
            } else {
                onDone(null)
            }
        }
    }

    private fun startBillingFlow(activity: Activity, details: ProductDetails) {
        val productBuilder = BillingFlowParams.ProductDetailsParams.newBuilder()
            .setProductDetails(details)
        if (details.productType == BillingClient.ProductType.SUBS) {
            val offerToken = details.subscriptionOfferDetails?.firstOrNull()?.offerToken
            if (offerToken.isNullOrBlank()) {
                onBillingNotice("billing_error")
                return
            }
            productBuilder.setOfferToken(offerToken)
        }
        val flowParams = BillingFlowParams.newBuilder()
            .setProductDetailsParamsList(listOf(productBuilder.build()))
            .build()
        val res = billingClient.launchBillingFlow(activity, flowParams)
        if (res.responseCode != BillingClient.BillingResponseCode.OK) {
            onBillingNotice("billing_error")
        }
    }

    private fun syncExistingPurchases(notifyNotice: Boolean) {
        val subsParams = QueryPurchasesParams.newBuilder()
            .setProductType(BillingClient.ProductType.SUBS)
            .build()
        val inappParams = QueryPurchasesParams.newBuilder()
            .setProductType(BillingClient.ProductType.INAPP)
            .build()

        billingClient.queryPurchasesAsync(subsParams) { subsResult, subsList ->
            if (subsResult.responseCode != BillingClient.BillingResponseCode.OK) {
                if (notifyNotice) onBillingNotice("billing_error")
                return@queryPurchasesAsync
            }
            billingClient.queryPurchasesAsync(inappParams) { inappResult, inappList ->
                if (inappResult.responseCode != BillingClient.BillingResponseCode.OK) {
                    if (notifyNotice) onBillingNotice("billing_error")
                    return@queryPurchasesAsync
                }
                val activeInapp = inappList.firstOrNull {
                    it.purchaseState == Purchase.PurchaseState.PURCHASED &&
                        it.products.contains(PRODUCT_ID_LIFETIME)
                }
                if (activeInapp != null) {
                    acknowledgeAndSyncPurchase(activeInapp)
                    if (notifyNotice) onBillingNotice("restored_active")
                    return@queryPurchasesAsync
                }
                val activeSub = subsList.firstOrNull {
                    it.purchaseState == Purchase.PurchaseState.PURCHASED &&
                        it.products.contains(PRODUCT_ID_ANNUAL)
                }
                if (activeSub != null) {
                    acknowledgeAndSyncPurchase(activeSub)
                    if (notifyNotice) onBillingNotice("restored_active")
                    return@queryPurchasesAsync
                }
                RustBridge.clearStoreEntitlement("googleplay", "Google Play 当前无有效权益")
                if (notifyNotice) onBillingNotice("restored_free")
            }
        }
    }

    private fun acknowledgeAndSyncPurchase(purchase: Purchase) {
        if (!purchase.isAcknowledged) {
            val ack = AcknowledgePurchaseParams.newBuilder()
                .setPurchaseToken(purchase.purchaseToken)
                .build()
            billingClient.acknowledgePurchase(ack) { }
        }
        val productId = purchase.products.firstOrNull().orEmpty()
        val isAnnual = productId == PRODUCT_ID_ANNUAL
        val planCode = if (isAnnual) "pro_annual" else "pro_lifetime"
        val purchasedAtSecs = (purchase.purchaseTime / 1000L).coerceAtLeast(1L)
        val expiresAtSecs = if (isAnnual) purchasedAtSecs + ONE_YEAR_SECS else 0L
        val receiptRef = purchase.orderId?.takeIf { it.isNotBlank() } ?: purchase.purchaseToken
        RustBridge.syncEntitlement(
            "googleplay",
            planCode,
            productId,
            receiptRef,
            purchasedAtSecs,
            expiresAtSecs,
            isAnnual && purchase.isAutoRenewing
        )
    }
}
