package com.liuchong.mbti

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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
}
