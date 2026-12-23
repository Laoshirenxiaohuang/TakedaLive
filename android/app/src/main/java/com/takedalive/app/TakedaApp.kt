package com.takedalive.app

import android.app.Application
import androidx.appcompat.app.AppCompatDelegate
import com.takedalive.app.data.AppPrefs

class TakedaApp : Application() {
    override fun onCreate() {
        super.onCreate()
        val mode = if (AppPrefs(this).themeMode == "dark") {
            AppCompatDelegate.MODE_NIGHT_YES
        } else {
            AppCompatDelegate.MODE_NIGHT_NO
        }
        AppCompatDelegate.setDefaultNightMode(mode)
    }
}
