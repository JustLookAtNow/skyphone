package com.skyphone.overlay.lsposed

import io.github.libxposed.service.XposedService
import io.github.libxposed.service.XposedServiceHelper
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow

internal object LsposedIntegration : XposedServiceHelper.OnServiceListener {
    private val connection = MutableStateFlow<XposedService?>(null)
    val service = connection.asStateFlow()

    init {
        XposedServiceHelper.registerListener(this)
    }

    override fun onServiceBind(service: XposedService) {
        connection.value = service
    }

    override fun onServiceDied(service: XposedService) {
        connection.compareAndSet(service, null)
    }
}
