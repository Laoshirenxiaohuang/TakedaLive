package com.takedalive.app.ui

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.text.style.ReplacementSpan

class RoundedBadgeSpan(
    private val bgColor: Int,
    private val fgColor: Int,
    private val radiusPx: Float,
    private val hPadPx: Float,
    private val vPadPx: Float,
    private val textScale: Float = 0.84f
) : ReplacementSpan() {

    private val rect = RectF()

    override fun getSize(
        paint: Paint,
        text: CharSequence,
        start: Int,
        end: Int,
        fm: Paint.FontMetricsInt?
    ): Int {
        val oldSize = paint.textSize
        paint.textSize = oldSize * textScale
        val width = (paint.measureText(text, start, end) + hPadPx * 2f).toInt()
        paint.textSize = oldSize
        return width
    }

    override fun draw(
        canvas: Canvas,
        text: CharSequence,
        start: Int,
        end: Int,
        x: Float,
        top: Int,
        y: Int,
        bottom: Int,
        paint: Paint
    ) {
        val oldColor = paint.color
        val oldSize = paint.textSize
        val oldFakeBold = paint.isFakeBoldText

        paint.textSize = oldSize * textScale
        paint.isFakeBoldText = true
        val textWidth = paint.measureText(text, start, end)
        val fm = paint.fontMetrics
        val textHeight = fm.descent - fm.ascent
        val centerY = y + (fm.ascent + fm.descent) / 2f

        rect.set(
            x,
            centerY - textHeight / 2f - vPadPx,
            x + textWidth + hPadPx * 2f,
            centerY + textHeight / 2f + vPadPx
        )

        paint.color = bgColor
        canvas.drawRoundRect(rect, radiusPx, radiusPx, paint)

        paint.color = fgColor
        canvas.drawText(text, start, end, x + hPadPx, y.toFloat(), paint)

        paint.color = oldColor
        paint.textSize = oldSize
        paint.isFakeBoldText = oldFakeBold
    }
}
