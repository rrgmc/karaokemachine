package com.rrgmc.karaokemachine.remotenative

import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import com.google.android.apps.common.testing.accessibility.framework.AccessibilityViewCheckResult
import com.google.android.apps.common.testing.accessibility.framework.checks.TouchTargetSizeCheck
import com.google.android.apps.common.testing.accessibility.framework.integrations.espresso.AccessibilityValidator
import java.util.Locale
import org.hamcrest.CustomTypeSafeMatcher

/**
 * Android's own checks, with the one exception that this app makes: a `RowButton` answers on 40 dp of width in
 * place of 48, because the ones beside it answer on the rest. Its height is 48 dp.
 */
fun ComposeTestRule.enableAndroidsChecks() = enableAccessibilityChecks(
    AccessibilityValidator().setRunChecksFromRootView(true).setSuppressingResultMatcher(
        object : CustomTypeSafeMatcher<AccessibilityViewCheckResult>("a button of a row") {
            override fun matchesSafely(result: AccessibilityViewCheckResult) =
                result.accessibilityHierarchyCheck == TouchTargetSizeCheck::class.java &&
                    "width is 40dp" in result.getMessage(Locale.ENGLISH)
        },
    ),
)
