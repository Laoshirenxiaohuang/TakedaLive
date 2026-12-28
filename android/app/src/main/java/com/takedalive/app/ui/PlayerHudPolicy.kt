package com.takedalive.app.ui

object PlayerHudPolicy {

    fun shouldShowHudOnPicartoPoll(
        isLive: Boolean,
        inPip: Boolean,
        isFullscreenOrLandscape: Boolean,
        currentlyVisible: Boolean
    ): Boolean {
        if (!isLive || inPip) return false
        return if (isFullscreenOrLandscape) currentlyVisible else true
    }

    fun shouldShowHudOnControllerVisibility(
        controllerVisible: Boolean,
        isLive: Boolean,
        inPip: Boolean,
        isFullscreenOrLandscape: Boolean,
        isLocked: Boolean
    ): Boolean? {
        if (!isLive || inPip) return false
        if (!isFullscreenOrLandscape || isLocked) return null
        return controllerVisible
    }

    fun shouldAutoHideHud(
        isFullscreenOrLandscape: Boolean,
        inPip: Boolean,
        isLive: Boolean
    ): Boolean = isFullscreenOrLandscape && !inPip && isLive

    fun shouldShowUpdateBanner(
        hasAlert: Boolean,
        dismissed: Boolean,
        isFullscreenOrLandscape: Boolean,
        inPip: Boolean
    ): Boolean = hasAlert && !dismissed && !isFullscreenOrLandscape && !inPip

    fun shouldAutoExitFullscreenOnOffline(
        isFullscreenOrLandscape: Boolean,
        inPip: Boolean,
        isLive: Boolean
    ): Boolean = !isLive && isFullscreenOrLandscape && !inPip
}
