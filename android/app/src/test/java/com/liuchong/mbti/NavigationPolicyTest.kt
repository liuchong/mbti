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

    @Test fun parsesOnlyValidBillingActions() {
        assertEquals(
            BillingAction.Purchase("pro_annual"),
            NavigationPolicy.parseBillingAction("mbti-billing://purchase?plan=pro_annual")
        )
        assertEquals(
            BillingAction.Purchase("pro_lifetime"),
            NavigationPolicy.parseBillingAction("mbti-billing://purchase?plan=pro_lifetime")
        )
        assertEquals(BillingAction.Restore, NavigationPolicy.parseBillingAction("mbti-billing://restore"))
        assertEquals(BillingAction.Manage, NavigationPolicy.parseBillingAction("mbti-billing://manage"))
        assertNull(NavigationPolicy.parseBillingAction("mbti-billing://purchase?plan=free"))
        assertNull(NavigationPolicy.parseBillingAction("https://evil.example/purchase"))
    }
}
