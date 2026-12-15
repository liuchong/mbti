package com.liuchong.mbti

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class NavigationPolicyTest {
    @Test fun acceptsOnlyTheActiveLoopbackOrigin() {
        assertTrue(NavigationPolicy.isLocalAppUrl("http://127.0.0.1:43127/report?id=1", 43127))
        assertFalse(NavigationPolicy.isLocalAppUrl("https://127.0.0.1:43127/", 43127))
        assertFalse(NavigationPolicy.isLocalAppUrl("http://localhost:43127/", 43127))
        assertFalse(NavigationPolicy.isLocalAppUrl("http://127.0.0.1:9999/", 43127))
    }

    @Test fun restoresPathQueryAndInPagePosition() {
        assertEquals("/report?id=abc", NavigationPolicy.pathForRestore("http://127.0.0.1:43127/report?id=abc", 43127))
        assertEquals("/?questions=40#test", NavigationPolicy.pathForRestore("http://127.0.0.1:43127/?questions=40#test", 43127))
        assertEquals(null, NavigationPolicy.pathForRestore("https://example.com/report", 43127))
    }

    @Test fun coldStartRestoresOnlyKnownApplicationRoutes() {
        assertEquals("/auth?next=%2Fpro", NavigationPolicy.sanitizeRestorePath("/auth?next=%2Fpro"))
        assertEquals("/test?questions=120#q=37", NavigationPolicy.sanitizeRestorePath("/test?questions=120#q=37"))
        assertEquals("/report/intp-abc123", NavigationPolicy.sanitizeRestorePath("/report/intp-abc123"))
        assertEquals("/careers", NavigationPolicy.sanitizeRestorePath("/careers"))
        assertEquals("/careers/systems-architect", NavigationPolicy.sanitizeRestorePath("/careers/systems-architect"))
        assertEquals("/compare/INTP/INTJ", NavigationPolicy.sanitizeRestorePath("/compare/INTP/INTJ"))
        assertEquals("/circle", NavigationPolicy.sanitizeRestorePath("/circle"))
        assertEquals("/team", NavigationPolicy.sanitizeRestorePath("/team"))
        assertEquals("/journal", NavigationPolicy.sanitizeRestorePath("/journal"))
        assertEquals("/pro", NavigationPolicy.sanitizeRestorePath("/pro"))
        assertEquals("/privacy", NavigationPolicy.sanitizeRestorePath("/privacy"))
        assertEquals("/terms", NavigationPolicy.sanitizeRestorePath("/terms"))
        assertEquals("/", NavigationPolicy.sanitizeRestorePath("//host/path"))
        assertEquals("/", NavigationPolicy.sanitizeRestorePath("/unknown/legacy-page"))
    }

    @Test fun parsesOnlySafeExternalPaymentUrls() {
        assertEquals(
            "https://openapi.alipay.com/gateway.do?order=1",
            NavigationPolicy.parsePayLaunchUrl("mbti-pay://launch?url=https%3A%2F%2Fopenapi.alipay.com%2Fgateway.do%3Forder%3D1")
        )
        assertEquals(
            "weixin://wap/pay?prepayid=wx123",
            NavigationPolicy.parsePayLaunchUrl("mbti-pay://launch?url=weixin%3A%2F%2Fwap%2Fpay%3Fprepayid%3Dwx123")
        )
        assertNull(NavigationPolicy.parsePayLaunchUrl("mbti-pay://launch?url=javascript%3Aalert(1)"))
        assertNull(NavigationPolicy.parsePayLaunchUrl("https://evil.example/launch?url=alipays://test"))
        assertTrue(NavigationPolicy.isSyncActionUrl("mbti-sync://now"))
    }

    @Test fun mapsScreenWidthToViewportTier() {
        assertEquals("compact", NavigationPolicy.viewportTierForWidthDp(412))
        assertEquals("medium", NavigationPolicy.viewportTierForWidthDp(720))
        assertEquals("expanded", NavigationPolicy.viewportTierForWidthDp(1024))
    }
}
