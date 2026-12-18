// Copyright 2025 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file).

use accesskit::{ActionHandler, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_android::{
    InjectingAdapter, jni,
    jni::{JavaVM, jni_sig, jni_str, objects::JObject},
};
use winit::{
    event::WindowEvent, event_loop::ActiveEventLoop, platform::android::ActiveEventLoopExtAndroid,
    window::Window,
};

pub struct Adapter {
    adapter: InjectingAdapter,
}

impl Adapter {
    pub fn new(
        event_loop: &ActiveEventLoop,
        _window: &Window,
        activation_handler: impl 'static + ActivationHandler + Send,
        action_handler: impl 'static + ActionHandler + Send,
        _deactivation_handler: impl 'static + DeactivationHandler,
    ) -> Self {
        let app = event_loop.android_app();
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _) };
        let adapter = vm
            .attach_current_thread(|env| -> jni::errors::Result<_> {
                let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as *mut _) };
                let native_activity_class =
                    env.find_class(jni_str!(jni = jni, "android/app/NativeActivity"))?;
                let view = if env.is_instance_of(&activity, &native_activity_class)? {
                    // NativeActivity renders into the window's own surface, so the
                    // decor view's origin matches the origin of the winit surface.
                    let window = env
                        .call_method(
                            &activity,
                            jni_str!(jni = jni, "getWindow"),
                            jni_sig!(jni = jni, "()Landroid/view/Window;"),
                            &[],
                        )?
                        .l()?;
                    env.call_method(
                        &window,
                        jni_str!(jni = jni, "getDecorView"),
                        jni_sig!(jni = jni, "()Landroid/view/View;"),
                        &[],
                    )?
                    .l()?
                } else {
                    env.get_field(
                        &activity,
                        jni_str!(jni = jni, "mSurfaceView"),
                        jni_sig!(
                            jni = jni,
                            "Lcom/google/androidgamesdk/GameActivity$InputEnabledSurfaceView;"
                        ),
                    )?
                    .l()?
                };
                Ok(InjectingAdapter::new(
                    env,
                    &view,
                    activation_handler,
                    action_handler,
                ))
            })
            .unwrap();
        Self { adapter }
    }

    pub fn update_if_active(&mut self, updater: impl FnOnce() -> TreeUpdate) {
        self.adapter.update_if_active(updater);
    }

    pub fn process_event(&mut self, _window: &Window, _event: &WindowEvent) {}
}
