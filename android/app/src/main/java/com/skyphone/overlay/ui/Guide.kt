package com.skyphone.overlay.ui

import android.content.Context
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT

fun Context.guide(next: () -> Unit, finish: () -> Unit) = stack().apply {
    put(stack(false).apply {
        put(label("Skyphone", 21, bold = true).apply { gravity = Gravity.START }, w = 0, weight = 1f)
        put(label("稍后", 16, muted).apply { action(click = finish) }, w = WRAP_CONTENT)
    })
    put(View(context), h = dp(20), weight = 1f)
    put(Brand(context, true), h = dp(if (resources.configuration.screenHeightDp < 510) 136 else 218))
    put(label("打开，直接说", 30, bold = true), 22)
    put(label("每次从图标打开，确认共享后即可连续说话。会话期间，语音和屏幕会实时发送至云端，Skyphone 会通过无障碍服务或 Root 按指令操作手机。", 16, muted), 16)
    put(label("悬浮窗可显示文字回复和会话时长，点按「停止」即可结束共享。也可在通知或首页静音、停止。静音时仍在共享屏幕。", 15, muted), 14)
    put(View(context), h = dp(32), weight = 1.6f)
    put(button("开启语音控制", true, next))
}
