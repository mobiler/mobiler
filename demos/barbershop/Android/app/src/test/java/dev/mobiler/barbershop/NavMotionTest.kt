package dev.mobiler.barbershop

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** ADR-0076: the push/pop motion values (Material shared axis X with fade-through, WebView exception). */
class NavMotionTest {
    @Test fun pushIsFadeThroughWithA30dpShift() {
        val m = navMotion(1u, 2u, webView = false)
        assertEquals(NavMove.PUSH, m.move)
        assertTrue(m.fadeThrough)
        assertFalse(m.fullWidth)
        assertEquals(300, m.durationMs)
        assertEquals(30, m.shiftDp)
        assertEquals(105, m.outFadeMs)
        assertEquals(105, m.inFadeDelayMs)
        assertTrue("never both visible", m.outFadeMs <= m.inFadeDelayMs)
    }

    @Test fun popMirrorsPush() {
        val m = navMotion(2u, 1u, webView = false)
        assertEquals(NavMove.POP, m.move)
        assertEquals(30, m.shiftDp)
        assertTrue(m.fadeThrough)
    }

    @Test fun lateralFadesThroughWithoutShift() {
        val m = navMotion(2u, 2u, webView = false)
        assertEquals(NavMove.LATERAL, m.move)
        assertEquals(0, m.shiftDp)
        assertTrue(m.fadeThrough)
    }

    @Test fun webViewSlidesFullWidthWithoutFade() {
        val m = navMotion(1u, 2u, webView = true)
        assertFalse(m.fadeThrough)
        assertTrue(m.fullWidth)
        assertEquals(300, m.durationMs)
    }

    @Test fun webViewLateralMoveIsInstant() {
        val m = navMotion(2u, 2u, webView = true)
        assertFalse(m.fadeThrough)
        assertFalse(m.fullWidth)
    }
}
