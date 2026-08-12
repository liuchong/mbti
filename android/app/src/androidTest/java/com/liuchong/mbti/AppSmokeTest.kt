package com.liuchong.mbti

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.uiautomator.By
import androidx.test.uiautomator.Until
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class AppSmokeTest {
    @get:Rule
    val activityRule = ActivityScenarioRule(MainActivity::class.java)

    @Test fun launchesRustBackedHomeAndSurvivesRecreation() {
        assertTrue("Android PDF export should contain bytes", RustBridge.verifyPdfExport() > 1_000)

        val device = androidx.test.uiautomator.UiDevice.getInstance(InstrumentationRegistry.getInstrumentation())
        assertTrue(device.wait(Until.hasObject(By.textContains("人格")), 15_000))

        activityRule.scenario.recreate()
        assertTrue(device.wait(Until.hasObject(By.textContains("人格")), 15_000))
    }
}
