package com.takedalive.app.net

import okhttp3.OkHttpClient
import java.util.concurrent.TimeUnit

object HttpClients {
    const val DESKTOP_UA =
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"

    val shared: OkHttpClient by lazy {
        OkHttpClient.Builder()
            .connectTimeout(15, TimeUnit.SECONDS)
            .readTimeout(25, TimeUnit.SECONDS)
            .writeTimeout(20, TimeUnit.SECONDS)
            .followRedirects(true)
            .followSslRedirects(true)
            .build()
    }

    val media: OkHttpClient by lazy {
        shared.newBuilder()
            .readTimeout(0, TimeUnit.MILLISECONDS)
            .addInterceptor { chain ->
                val req = chain.request().newBuilder()
                    .header("User-Agent", DESKTOP_UA)
                    .header("Referer", "https://picarto.tv/")
                    .build()
                chain.proceed(req)
            }
            .build()
    }

    val ws: OkHttpClient by lazy {
        shared.newBuilder()
            .readTimeout(0, TimeUnit.MILLISECONDS)
            .pingInterval(0, TimeUnit.SECONDS)
            .build()
    }
}
