package com.liuchong.mbti

import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.uiautomator.By
import androidx.test.uiautomator.Until
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

@RunWith(AndroidJUnit4::class)
class AppSmokeTest {
    @get:Rule
    val activityRule = ActivityScenarioRule(MainActivity::class.java)

    @Test fun launchesRustBackedHomeAndSurvivesRecreation() {
        assertTrue("Android PDF export should contain bytes", RustBridge.verifyPdfExport() > 1_000)

        val device = androidx.test.uiautomator.UiDevice.getInstance(InstrumentationRegistry.getInstrumentation())
        assertTrue(device.wait(Until.hasObject(By.text("人格探索")), 15_000))
        assertTrue(device.wait(Until.hasObject(By.text("首页")), 5_000))
        assertTrue("the native root viewport must not scroll", evaluateBoolean(
            "document.scrollingElement.scrollHeight === document.scrollingElement.clientHeight",
        ))

        val quickVersion = device.wait(Until.findObject(By.descContains("40 核心探索")), 15_000)
        assertTrue("40-question option should be visible", quickVersion != null)
        assertTrue(evaluateBoolean("(()=>{location.href='/test?questions=40&restart=1';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('聚会结束后我通常更有精神')"))
        assertTrue(evaluateBoolean("document.body.innerText.includes('聚会结束后我更想安静待一会儿')"))
        assertTrue(evaluateBoolean("document.body.innerText.includes('两边相近')"))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('.native-question.active input[value=\\\"0\\\"]').click();return true})()",
        ))
        SystemClock.sleep(350)
        assertTrue("a newly answered question should advance automatically", evaluateBoolean(
            "document.getElementById('assessment-current').textContent.trim() === '2'",
        ))

        assertTrue(evaluateBoolean(
            "(()=>{document.getElementById('assessment-previous').click();return true})()",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('.native-question.active input[value=\\\"1\\\"]').click();return true})()",
        ))
        SystemClock.sleep(350)
        assertTrue("editing an already answered question must stay on that question", evaluateBoolean(
            "document.getElementById('assessment-current').textContent.trim() === '1'",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.getElementById('assessment-next').click();" +
                "document.querySelector('.native-question.active input[value=\\\"0\\\"]').click();return true})()",
        ))
        SystemClock.sleep(350)
        assertTrue(evaluateBoolean("document.getElementById('assessment-current').textContent.trim() === '3'"))

        activityRule.scenario.recreate()
        assertTrue(device.wait(Until.hasObject(By.text("核心偏好")), 15_000))
        assertTrue(evaluateBoolean("document.getElementById('assessment-current').textContent.trim() === '3'"))
        assertTrue(evaluateBoolean("document.body.innerText.includes('两边相近')"))

        assertTrue(evaluateBoolean("(()=>{location.href='/test?questions=120&restart=1';return true})()"))
        assertTrue(device.wait(Until.hasObject(By.text("核心偏好")), 15_000))
        assertTrue(evaluateBoolean("document.querySelectorAll('.native-question').length === 120"))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelectorAll('.native-question').forEach(question=>{" +
                "question.querySelector('input[value=\\\"0\\\"]').checked=true});return true})()",
        ))
        assertTrue(evaluateBoolean("(()=>{document.getElementById('native-test').requestSubmit();return true})()"))
        assertTrue("a complete 120-question submission should open its report",
            device.wait(Until.hasObject(By.text("你的人格画像")), 20_000))
        assertTrue(evaluateBoolean("location.pathname.startsWith('/report/')"))
        assertTrue(evaluateBoolean("document.body.innerText.includes('SQLite 数据库')"))
        assertTrue(evaluateBoolean("document.querySelectorAll('.native-metric-link').length === 4"))
        assertTrue(evaluateBoolean("document.querySelector('[data-native-back]') !== null"))
        assertTrue(evaluateBoolean("(()=>{document.querySelector('.native-metric-link').click();return true})()"))
        assertTrue(evaluateBoolean(
            "document.getElementById('dimension-ei').closest('[data-native-pane]').hidden === false",
        ))
        assertTrue(evaluateBoolean("(()=>{document.querySelector('[data-native-back]').click();return true})()"))
        assertTrue(evaluateBoolean(
            "document.querySelector('[data-native-pane=\\\"0\\\"]').hidden === false",
        ))

        assertTrue(evaluateBoolean("(()=>{location.href='/history';return true})()"))
        assertTrue(device.wait(Until.hasObject(By.text("测评记录")), 15_000))
        assertTrue(evaluateBoolean("document.body.innerText.includes('120 题')"))

        assertTrue(evaluateBoolean("(()=>{location.href='/';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('我的人格')"))
        assertTrue(evaluateBoolean("document.getElementById('native-member-home').hidden === false"))
        assertTrue(evaluateBoolean("document.getElementById('native-member-count').textContent === '120'"))
        assertTrue(evaluateBoolean("document.body.innerText.includes('只补 80 道新题')"))
        assertTrue(evaluateBoolean("(()=>{location.href='/test?questions=200&upgrade=1';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('已复用 120 题')"))
        assertTrue("a 120-to-200 upgrade should start at the first new question", evaluateBoolean(
            "document.getElementById('assessment-current').textContent.trim() === '121'",
        ))

        assertTrue(evaluateBoolean("(()=>{location.href='/accounts';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('用户档案')"))
        assertTrue(evaluateBoolean(
            "(()=>{const input=document.querySelector('.native-create-account input');" +
                "input.value='测试档案';input.form.requestSubmit();return true})()",
        ))
        SystemClock.sleep(900)
        assertTrue("a new account must start without another account's personality", evaluateBoolean(
            "location.pathname === '/' && document.getElementById('native-guest-home').hidden === false",
        ))
        assertTrue(evaluateBoolean("(()=>{location.href='/accounts';return true})()"))
        SystemClock.sleep(700)
        assertTrue(evaluateBoolean("document.body.innerText.includes('测试档案')"))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('form[action=\"/accounts/switch\"]').requestSubmit();return true})()",
        ))
        SystemClock.sleep(900)
        assertTrue("switching back must restore the original report", evaluateBoolean(
            "location.pathname === '/' && document.getElementById('native-member-count').textContent === '120'",
        ))

        assertTrue(evaluateBoolean("(()=>{location.href='/types';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean(
            "location.pathname === '/types' && document.body.innerText.includes('16 种理解世界的方式')",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelectorAll('[data-native-page]')[1].click();" +
                "const pane=document.querySelector('[data-native-pane=\"1\"]');" +
                "pane.scrollTop=pane.scrollHeight;pane.dispatchEvent(new Event('scroll'));" +
                "return pane.scrollTop > 0})()",
        ))
        SystemClock.sleep(250)
        assertTrue(evaluateBoolean(
            "Number(sessionStorage.getItem('mbti-native-scroll:/types:1')) > 0",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('[data-native-pane=\"1\"] .native-type-list a:last-child').click();return true})()",
        ))
        SystemClock.sleep(1_200)
        assertTrue(evaluateBoolean(
            "location.pathname === '/type/ESFP'",
        ))
        assertTrue(evaluateBoolean("(()=>{history.back();return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean(
            "location.pathname === '/types' && document.body.innerText.includes('选择一种人格')",
        ))
        assertTrue("returning from a personality must restore its list pane and scroll position",
            evaluateBoolean(
                "document.querySelector('[data-native-pane=\"1\"]').hidden === false && " +
                    "document.querySelector('[data-native-pane=\"1\"]').scrollTop > 0",
            ))
    }

    private fun evaluateBoolean(script: String): Boolean {
        val latch = CountDownLatch(1)
        var result = false
        activityRule.scenario.onActivity { activity ->
            val webView = findWebView(activity.window.decorView)
            webView?.evaluateJavascript("Boolean($script)") { value ->
                result = value == "true"
                latch.countDown()
            } ?: latch.countDown()
        }
        assertTrue("JavaScript evaluation timed out", latch.await(5, TimeUnit.SECONDS))
        return result
    }

    private fun findWebView(view: View): WebView? {
        if (view is WebView) return view
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) {
                findWebView(view.getChildAt(index))?.let { return it }
            }
        }
        return null
    }
}
