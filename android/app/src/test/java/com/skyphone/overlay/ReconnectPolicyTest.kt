package com.skyphone.overlay.service

import com.skyphone.overlay.service.ReconnectPolicy.Action.*
import com.skyphone.overlay.net.SkydiveHttpException
import org.junit.Assert.*
import org.junit.Test

class ReconnectPolicyTest {
    private val p = ReconnectPolicy()

    @Test fun timerStartsOnFirstReadyAndSurvivesReconnect() {
        p.connecting(100)
        assertNull(p.firstReadyAt)
        assertEquals(REPLACE, p.failed(1_000))
        assertEquals(CONNECT, p.tick(2_000, true))
        assertNull(p.firstReadyAt)

        assertEquals(3_500L, p.ready(3_500))
        assertEquals(REPLACE, p.failed(5_000))
        assertEquals(3_500L, p.firstReadyAt)
        assertEquals(CONNECT, p.tick(7_000, true))
        assertEquals(3_500L, p.ready(8_000))
        p.stop()
        assertNull(p.firstReadyAt)
    }

    @Test fun shortLossKeepsPeer() {
        p.network(false, 0)
        assertEquals(WAIT, p.tick(4999, true))
        p.network(true, 4999)
        assertEquals(WAIT, p.tick(6000, true))
    }

    @Test fun duplicateFailuresDoNotSpawnExtraPeers() {
        p.network(false, 0)
        assertEquals(REPLACE, p.tick(5000, false))
        assertEquals(WAIT, p.failed(5100))
        assertEquals(WAIT, p.tick(6000, false))
        assertEquals(CONNECT, p.tick(7000, true))
        assertEquals(WAIT, p.tick(7100, true))
        assertEquals(REPLACE, p.tick(37000, true))
        assertEquals(WAIT, p.tick(38999, true))
        assertEquals(CONNECT, p.tick(39000, true))
    }

    @Test fun stopIsFinal() {
        p.failed(0)
        p.stop()
        assertEquals(WAIT, p.tick(5000, true))
        assertEquals(WAIT, p.failed(5200))
    }

    @Test fun offlineTimeout() {
        p.failed(0)
        assertEquals(GIVE_UP, p.tick(180000, false))
    }

    @Test fun retryLimitAndReset() {
        var now = 0L
        repeat(6) {
            assertEquals(REPLACE, p.failed(now))
            now += 1000L shl it
            assertEquals(CONNECT, p.tick(now, true))
        }
        assertEquals(GIVE_UP, p.failed(now))
        p.ready(now)
        p.tick(now+15000, true)
        assertEquals(REPLACE, p.failed(now+16000))
        assertEquals(CONNECT, p.tick(now+17000, true))
    }

    @Test fun noAuthQuotaOrCertificateRetries() {
        for (code in listOf(400,401,403,429)) assertFalse(ReconnectPolicy.transient(SkydiveHttpException(code,"")))
        assertFalse(ReconnectPolicy.transient(javax.net.ssl.SSLHandshakeException("certificate")
            .apply { initCause(java.security.cert.CertificateException()) }))
        assertFalse(ReconnectPolicy.transient(javax.net.ssl.SSLPeerUnverifiedException("")))
        assertTrue(ReconnectPolicy.transient(javax.net.ssl.SSLHandshakeException("socket closed")))
        assertTrue(ReconnectPolicy.transient(java.net.SocketTimeoutException()))
        assertTrue(ReconnectPolicy.transient(SkydiveHttpException(503,"")))
    }
}
