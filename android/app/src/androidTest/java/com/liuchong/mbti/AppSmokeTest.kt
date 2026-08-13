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
        assertTrue("answering must update the visible completion percentage", evaluateBoolean(
            "document.getElementById('assessment-percent').textContent.trim() === '3%'",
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
        assertTrue(evaluateBoolean("document.body.innerText.includes('开始新的测评')"))
        assertTrue(evaluateBoolean("!document.body.innerText.includes('还没有测评记录')"))

        assertTrue(evaluateBoolean("(()=>{location.href='/';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('我的人格')"))
        assertTrue(evaluateBoolean("document.getElementById('native-member-home').hidden === false"))
        assertTrue(evaluateBoolean("document.getElementById('native-member-count').textContent === '120'"))
        assertTrue("a balanced result must display 0% instead of a missing value", evaluateBoolean(
            "document.getElementById('native-member-confidence').textContent === '0%'",
        ))
        assertTrue(evaluateBoolean("document.body.innerText.includes('只需补充 80 道新题')"))
        assertTrue(evaluateBoolean(
            "(()=>{const link=document.getElementById('native-member-avatar-link');" +
                "const url=new URL(link.href);return url.pathname.startsWith('/report/') && url.searchParams.get('pane')==='0'})()",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{const link=document.getElementById('native-member-avatar-link');" +
                "const path=new URL(link.href).pathname;sessionStorage.setItem('mbti-native-pane:'+path,'5');" +
                "link.click();return true})()",
        ))
        SystemClock.sleep(700)
        assertTrue("clicking the homepage avatar must navigate to its report", evaluateBoolean(
            "location.pathname.startsWith('/report/')",
        ))
        assertTrue("the homepage avatar must always open the report overview", evaluateBoolean(
            "document.querySelector('[data-native-pane=\"0\"]').hidden === false",
        ))
        assertTrue(evaluateBoolean("(()=>{location.href='/test?questions=200&upgrade=1';return true})()"))
        SystemClock.sleep(800)
        assertTrue(evaluateBoolean("document.body.innerText.includes('已复用 120 题')"))
        assertTrue("a 120-to-200 upgrade should start at the first new question", evaluateBoolean(
            "document.getElementById('assessment-current').textContent.trim() === '121'",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelectorAll('.native-question').forEach(question=>{" +
                "if(!question.querySelector('input:checked'))question.querySelector('input[value=\\\"0\\\"]').checked=true});" +
                "document.getElementById('native-test').requestSubmit();return true})()",
        ))
        SystemClock.sleep(900)
        assertTrue("completing the upgrade should create a 200-question report", evaluateBoolean(
            "location.pathname.startsWith('/report/') && document.body.innerText.includes('已累计 200 道')",
        ))
        assertTrue("the neutral 200-question baseline should be balanced", evaluateBoolean(
            "[...document.querySelectorAll('.native-metric-link')].every(button=>button.innerText.includes('50%'))",
        ))
        assertTrue(evaluateBoolean("(()=>{location.href='/test?continuous=1';return true})()"))
        SystemClock.sleep(700)
        assertTrue(evaluateBoolean("document.querySelectorAll('.native-question').length === 20"))
        assertTrue("a continuous batch must not repeat a question with only A and B swapped", evaluateBoolean(
            "(()=>{const signatures=[...document.querySelectorAll('.native-question')].map(question=>{" +
                "const poles=[...question.querySelectorAll('.native-poles p')].map(node=>node.textContent.trim()).sort();" +
                "return [question.querySelector('legend em').textContent.trim(),question.querySelector('legend b').textContent.trim(),...poles].join('|')});" +
                "return new Set(signatures).size===signatures.length})()",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelectorAll('.native-question').forEach(question=>{" +
                "question.querySelector('input[value=\\\"-3\\\"]').checked=true});" +
                "document.getElementById('native-test').requestSubmit();return true})()",
        ))
        SystemClock.sleep(900)
        assertTrue("continuous answers must update the accumulated count", evaluateBoolean(
            "location.pathname.startsWith('/report/') && document.body.innerText.includes('已累计 220 道')",
        ))
        assertTrue("continuous answers must update all four visible percentages", evaluateBoolean(
            "[...document.querySelectorAll('.native-metric-link')].every(button=>{" +
                "const match=button.innerText.match(/(\\d+)%/);return match && Number(match[1])>50})",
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
            "location.pathname === '/' && document.getElementById('native-member-count').textContent === '220'",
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

        assertTrue("all personality pager labels should open their matching pane", evaluateBoolean(
            "(()=>[...document.querySelectorAll('[data-native-page]')].every((button,index)=>{" +
                "button.click();return document.querySelector('[data-native-pane=\\\"'+index+'\\\"]').hidden===false}))()",
        ))
        assertTrue("moving right in bottom navigation should animate forward", evaluateBoolean(
            "(()=>{document.querySelector('[data-native-nav-index=\"2\"]').click();" +
                "return document.documentElement.classList.contains('native-leaving-forward')})()",
        ))
        SystemClock.sleep(500)
        assertTrue(evaluateBoolean("location.pathname === '/compatibility'"))
        assertTrue("every relationship landing pager should be clickable", evaluateBoolean(
            "(()=>[...document.querySelectorAll('[data-native-page]')].every((button,index)=>{" +
                "button.click();return document.querySelector('[data-native-pane=\\\"'+index+'\\\"]').hidden===false}))()",
        ))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('[data-native-page=\"1\"]').click();" +
                "document.getElementById('native-pair-form').requestSubmit();return true})()",
        ))
        SystemClock.sleep(700)
        assertTrue(evaluateBoolean("/^\\/compatibility\\/[A-Z]{4}\\/[A-Z]{4}$/.test(location.pathname)"))
        assertTrue("all relationship report pages should be reachable", evaluateBoolean(
            "(()=>[...document.querySelectorAll('[data-native-page]')].every((button,index)=>{" +
                "button.click();return document.querySelector('[data-native-pane=\\\"'+index+'\\\"]').hidden===false}))()",
        ))
        assertTrue("relationship metrics should target a concrete explanation", evaluateBoolean(
            "document.querySelector('.native-score-list button').dataset.nativeFocus === 'pair-conversation'",
        ))
        assertTrue("moving right to growth should animate forward", evaluateBoolean(
            "(()=>{document.querySelector('[data-native-nav-index=\"3\"]').click();" +
                "return document.documentElement.classList.contains('native-leaving-forward')})()",
        ))
        SystemClock.sleep(500)
        assertTrue(evaluateBoolean("location.pathname === '/services'"))
        assertTrue("all development overview modules should be clickable and useful", evaluateBoolean(
            "(()=>[...document.querySelectorAll('[data-native-page]')].every((button,index)=>{" +
                "button.click();const pane=document.querySelector('[data-native-pane=\\\"'+index+'\\\"]');" +
                "return pane.hidden===false && pane.innerText.trim().length>20}))()",
        ))
        for (route in listOf("career", "learning", "relationships", "growth")) {
            assertTrue(evaluateBoolean(
                "(()=>{document.querySelector('.native-route-tabs a[href=\"/services/$route\"]').click();return true})()",
            ))
            SystemClock.sleep(450)
            assertTrue(evaluateBoolean("location.pathname === '/services/$route'"))
            assertTrue("service pages must include actionable observation, action, and evidence", evaluateBoolean(
                "(()=>{document.querySelector('[data-native-page=\"1\"]').click();" +
                    "const text=document.querySelector('[data-native-pane=\"1\"]').innerText;" +
                    "return text.includes('先观察') && text.includes('下一步行动') && text.includes('怎样验证有效')})()",
            ))
            assertTrue(evaluateBoolean(
                "(()=>[...document.querySelectorAll('[data-native-page]')].every((button,index)=>{" +
                    "button.click();return document.querySelector('[data-native-pane=\\\"'+index+'\\\"]').hidden===false}))()",
            ))
        }
        assertTrue("moving left in bottom navigation should animate backward", evaluateBoolean(
            "(()=>{document.querySelector('[data-native-nav-index=\"0\"]').click();" +
                "return document.documentElement.classList.contains('native-leaving-back')})()",
        ))
        SystemClock.sleep(500)
        assertTrue(evaluateBoolean("location.pathname === '/'"))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('.native-account-entry').click();return true})()",
        ))
        SystemClock.sleep(500)
        assertTrue(evaluateBoolean("location.pathname === '/accounts'"))
        assertTrue(evaluateBoolean(
            "(()=>{document.querySelector('.native-history-bar a').click();return true})()",
        ))
        SystemClock.sleep(500)
        assertTrue(evaluateBoolean("location.pathname === '/'"))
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
