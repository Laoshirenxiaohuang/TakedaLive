# Keep Media3 / ExoPlayer classes referenced reflectively
-keep class androidx.media3.** { *; }
-dontwarn androidx.media3.**

# Keep OkHttp / Okio
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**
-keepattributes Signature,InnerClasses,EnclosingMethod,*Annotation*

# Keep app data models
-keep class com.takedalive.app.net.** { *; }
-keep class com.takedalive.app.storage.** { *; }
