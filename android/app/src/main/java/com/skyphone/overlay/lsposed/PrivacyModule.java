package com.skyphone.overlay.lsposed;

import android.hardware.display.DisplayManager;
import android.util.Log;
import android.view.Surface;

import java.lang.reflect.Method;

import io.github.libxposed.api.XposedModule;

import static com.skyphone.overlay.capture.ProjectionCapturerKt.ROOT_PROJECTION_NAME;

/** Enhances the Root-mode MediaProjection virtual display inside system_server. */
public final class PrivacyModule extends XposedModule {
    private static final String TAG = "SkyphoneLSPosed";

    @Override
    public void onSystemServerStarting(SystemServerStartingParam param) {
        try {
            ClassLoader loader = param.getClassLoader();
            Class<?> adapter = loader.loadClass("com.android.server.display.VirtualDisplayAdapter");
            // VirtualDisplayConfig exists on Android 13 as a hidden framework API.
            Class<?> displayConfig = loader.loadClass("android.hardware.display.VirtualDisplayConfig");
            Method getDisplayName = displayConfig.getMethod("getName");
            boolean installed = false;
            for (Method method : adapter.getDeclaredMethods()) {
                Class<?>[] types = method.getParameterTypes();
                int config = types.length - 1;
                // Android 13 and later: callback, projection, owner UID, owner package,
                // [unique ID], surface, flags, virtual display configuration.
                if (!method.getName().equals("createVirtualDisplayLocked") || types.length < 7 ||
                        types[2] != int.class || types[3] != String.class ||
                        types[config - 2] != Surface.class || types[config - 1] != int.class ||
                        types[config] != displayConfig) continue;

                int flagsIndex = config - 1;
                hook(method).intercept(chain -> {
                    String owner = (String) chain.getArg(3);
                    if (chain.getArg(1) == null || !isSkyphone(owner) ||
                            !ROOT_PROJECTION_NAME.equals(getDisplayName.invoke(chain.getArg(config)))) {
                        return chain.proceed();
                    }

                    Object[] args = chain.getArgs().toArray();
                    args[flagsIndex] = (int) args[flagsIndex] | DisplayManager.VIRTUAL_DISPLAY_FLAG_SECURE;
                    log(Log.INFO, TAG, "Enhanced Skyphone Root virtual display");
                    return chain.proceed(args);
                });
                installed = true;
            }
            log(installed ? Log.INFO : Log.WARN, TAG,
                    installed ? "Virtual display hook installed" : "Virtual display method not found");
        } catch (Exception | LinkageError error) {
            log(Log.WARN, TAG, "Unable to install the virtual display hook", error);
        }
    }

    private static boolean isSkyphone(String owner) {
        return "com.skyphone.overlay".equals(owner) || "com.skyphone.overlay.debug".equals(owner);
    }
}
