package com.takedalive.app.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PlayerHudPolicyTest {

    @Test
    fun pollInPipAlwaysHidesHud() {
        assertFalse(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = true,
                isFullscreenOrLandscape = false,
                currentlyVisible = true
            )
        )
        assertFalse(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = true,
                isFullscreenOrLandscape = true,
                currentlyVisible = true
            )
        )
    }

    @Test
    fun pollInFullscreenDoesNotForceShowHud() {
        assertFalse(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = true,
                currentlyVisible = false
            )
        )
        assertTrue(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = true,
                currentlyVisible = true
            )
        )
    }

    @Test
    fun pollInPortraitShowsWhenLiveAndHidesWhenOffline() {
        assertTrue(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = false,
                currentlyVisible = false
            )
        )
        assertFalse(
            PlayerHudPolicy.shouldShowHudOnPicartoPoll(
                isLive = false,
                inPip = false,
                isFullscreenOrLandscape = false,
                currentlyVisible = true
            )
        )
    }

    @Test
    fun controllerVisibilitySyncsInUnlockedFullscreenOnly() {
        assertEquals(
            true,
            PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                controllerVisible = true,
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = true,
                isLocked = false
            )
        )
        assertEquals(
            false,
            PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                controllerVisible = false,
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = true,
                isLocked = false
            )
        )
        assertEquals(
            false,
            PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                controllerVisible = true,
                isLive = true,
                inPip = true,
                isFullscreenOrLandscape = true,
                isLocked = false
            )
        )
        assertNull(
            PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                controllerVisible = false,
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = false,
                isLocked = false
            )
        )
        assertNull(
            PlayerHudPolicy.shouldShowHudOnControllerVisibility(
                controllerVisible = false,
                isLive = true,
                inPip = false,
                isFullscreenOrLandscape = true,
                isLocked = true
            )
        )
    }

    @Test
    fun autoHideEnabledOnlyInLiveFullscreenOutsidePip() {
        assertTrue(PlayerHudPolicy.shouldAutoHideHud(isFullscreenOrLandscape = true, inPip = false, isLive = true))
        assertFalse(PlayerHudPolicy.shouldAutoHideHud(isFullscreenOrLandscape = false, inPip = false, isLive = true))
        assertFalse(PlayerHudPolicy.shouldAutoHideHud(isFullscreenOrLandscape = true, inPip = true, isLive = true))
        assertFalse(PlayerHudPolicy.shouldAutoHideHud(isFullscreenOrLandscape = true, inPip = false, isLive = false))
    }

    @Test
    fun updateBannerHiddenInFullscreenAndPip() {
        assertTrue(PlayerHudPolicy.shouldShowUpdateBanner(hasAlert = true, dismissed = false, isFullscreenOrLandscape = false, inPip = false))
        assertFalse(PlayerHudPolicy.shouldShowUpdateBanner(hasAlert = true, dismissed = false, isFullscreenOrLandscape = true, inPip = false))
        assertFalse(PlayerHudPolicy.shouldShowUpdateBanner(hasAlert = true, dismissed = false, isFullscreenOrLandscape = false, inPip = true))
        assertFalse(PlayerHudPolicy.shouldShowUpdateBanner(hasAlert = true, dismissed = true, isFullscreenOrLandscape = false, inPip = false))
        assertFalse(PlayerHudPolicy.shouldShowUpdateBanner(hasAlert = false, dismissed = false, isFullscreenOrLandscape = false, inPip = false))
    }

    @Test
    fun autoExitFullscreenWhenOfflineOutsidePip() {
        assertTrue(PlayerHudPolicy.shouldAutoExitFullscreenOnOffline(isFullscreenOrLandscape = true, inPip = false, isLive = false))
        assertFalse(PlayerHudPolicy.shouldAutoExitFullscreenOnOffline(isFullscreenOrLandscape = true, inPip = true, isLive = false))
        assertFalse(PlayerHudPolicy.shouldAutoExitFullscreenOnOffline(isFullscreenOrLandscape = true, inPip = false, isLive = true))
        assertFalse(PlayerHudPolicy.shouldAutoExitFullscreenOnOffline(isFullscreenOrLandscape = false, inPip = false, isLive = false))
    }
}
