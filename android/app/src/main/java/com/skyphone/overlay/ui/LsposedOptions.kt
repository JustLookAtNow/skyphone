package com.skyphone.overlay.ui

import android.app.AlertDialog
import com.skyphone.overlay.MainActivity

internal fun MainActivity.showLsposedOptions() {
    AlertDialog.Builder(this).setTitle("LSPosed 增强")
        .setMessage(
            "在支持现代 Xposed API（101 或以上）的 LSPosed 管理器中启用 Skyphone，" +
                "保留推荐的「系统框架」作用域并重启手机。开启 Root 模式后即可尝试共享受保护的页面并执行点按。" +
                "\n\n屏幕共享期间，原本受保护的画面也可能发送给 ChatGPT。" +
                "\n\n如果已安装具有相同能力的模块，可以忽略 Skyphone 自带的 LSPosed 增强功能。",
        )
        .setPositiveButton("知道了", null)
        .show()
}
