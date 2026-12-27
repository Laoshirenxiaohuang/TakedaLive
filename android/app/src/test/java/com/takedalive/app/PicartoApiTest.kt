package com.takedalive.app

import com.takedalive.app.net.PicartoApi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PicartoApiTest {

    @Test
    fun parseInternAndMergeMistExtractsStreamsAndVideoInfo() {
        val internJson = """
            {
              "channel": {
                "name": "TakedaHiromitu01",
                "online": true,
                "streaming": true,
                "title": "Sketching",
                "viewers": 232,
                "followers_count": 10500,
                "adult": false
              },
              "getLoadBalancerUrl": {
                "url": "http://edge1-eu-west.picarto.tv",
                "origin": "edge1-eu-west"
              },
              "getMultiStreams": {
                "streams": [
                  { "name": "TakedaHiromitu01", "online": true, "streaming": true, "stream_name": "golive+TakedaHiromitu01" }
                ]
              }
            }
        """.trimIndent()

        val (status, lb) = PicartoApi.parseInternDetail("TakedaHiromitu01", "01:30:00", internJson)
        assertTrue(status.online)
        assertEquals(232L, status.viewers)
        assertEquals("https://edge1-eu-west.picarto.tv", lb)
        assertEquals("golive+TakedaHiromitu01", status.streamName)

        val mistJson = """
            {
              "source": [
                { "type": "html5/application/vnd.apple.mpegurl", "url": "https://edge1-eu-west.picarto.tv/hls/live.m3u8" },
                { "type": "html5/video/mp4", "url": "https://edge1-eu-west.picarto.tv/live.mp4" }
              ],
              "meta": {
                "tracks": {
                  "video_1": { "type": "video", "codec": "H264", "width": 1280, "height": 720, "fpks": 30000 },
                  "audio_1": { "type": "audio", "codec": "AAC", "rate": 48000 }
                }
              }
            }
        """.trimIndent()

        val merged = PicartoApi.mergeMistJson(status, mistJson)
        assertEquals("https://edge1-eu-west.picarto.tv/hls/live.m3u8", merged.hlsUrl)
        assertEquals("https://edge1-eu-west.picarto.tv/live.mp4", merged.mp4Url)
        assertTrue(merged.videoInfo?.contains("H264 1280x720 30fps") == true)
        assertTrue(merged.videoInfo?.contains("AAC 48000Hz") == true)
    }

    @Test
    fun mergeV1AddsLastLiveAndThumbnail() {
        val base = PicartoApi.parseInternDetail(
            "TakedaHiromitu01",
            "01:30:00",
            """{"channel":{"name":"TakedaHiromitu01","online":false}}"""
        ).first
        val v1Json = """
            {
              "name": "TakedaHiromitu01",
              "online": false,
              "last_live": "2026-12-13 09:17:44",
              "thumbnails": { "web_large": "https://picarto.tv/thumb.jpg" }
            }
        """.trimIndent()
        val merged = PicartoApi.mergeV1Channel(base, v1Json)
        assertEquals("2026-12-13 09:17:44", merged.lastLive)
        assertEquals("https://picarto.tv/thumb.jpg", merged.thumbnail)
    }

    @Test
    fun edgeNormalizationAndDefaults() {
        assertEquals("auto", PicartoApi.normalizeEdge("auto"))
        assertEquals("edge1-us-newyork", PicartoApi.normalizeEdge("edge1-us-newyork"))
        assertEquals("edge1-eu-west", PicartoApi.normalizeEdge("https://edge1-eu-west.picarto.tv/"))
        assertEquals("auto", PicartoApi.normalizeEdge("bad-edge"))
        assertEquals("https://edge1-us-miami.picarto.tv", PicartoApi.edgeBaseUrl("edge1-us-miami"))
    }

    @Test
    fun mergeMistExtractsBitrateAndSortPrefersThroughput() {
        val base = PicartoApi.parseInternDetail(
            "TakedaHiromitu01",
            "01:30:00",
            """{"channel":{"name":"TakedaHiromitu01","online":true}}"""
        ).first
        val mistJson = """
            {
              "source": [],
              "meta": {
                "tracks": {
                  "v": { "type": "video", "codec": "H264", "width": 1280, "height": 720, "fpks": 30000, "bps": 437518 },
                  "a": { "type": "audio", "codec": "AAC", "rate": 48000, "bps": 16000 }
                }
              }
            }
        """.trimIndent()
        val merged = PicartoApi.mergeMistJson(base, mistJson)
        assertEquals(443L, merged.videoBitrateKbps)

        val sorted = PicartoApi.sortEdgeProbeResults(
            listOf(
                com.takedalive.app.net.EdgeProbeResult("la", true, 150L, 68L),
                com.takedalive.app.net.EdgeProbeResult("eu", true, 210L, 220L),
                com.takedalive.app.net.EdgeProbeResult("dead", false, null, null)
            )
        )
        assertEquals("eu", sorted[0].edge)
        assertEquals("la", sorted[1].edge)
        assertEquals("dead", sorted[2].edge)
    }
}
