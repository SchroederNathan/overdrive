// The SurfaceView owns the Java object. Rust takes the ANativeWindow reference
// returned by fromSurface and drops it before we acknowledge surfaceDestroyed.
#include <android/native_window_jni.h>
#include <jni.h>
#include "overslop.h"

#define METHOD(type, name) JNIEXPORT type JNICALL Java_dev_nathanschroeder_overslop_Game_##name
#define GAME ((Overslop *)(uintptr_t)handle)

METHOD(jlong, create)(JNIEnv *env, jclass cls, jint entry, jlong prefs) {
    return (jlong)(uintptr_t)overslop_new(entry, prefs);
}

METHOD(void, viewport)(JNIEnv *env, jclass cls, jlong handle, jobject surface,
        jint width, jint height, jint w, jint h, jint l, jint t, jint r, jint b) {
    OSViewport view = {width, height, w, h, l, t, r, b};
    if (surface) {
        ANativeWindow *window = ANativeWindow_fromSurface(env, surface);
        if (window) overslop_attach(GAME, window, view);
    } else {
        overslop_resize(GAME, view);
    }
}

METHOD(void, detach)(JNIEnv *env, jclass cls, jlong handle) { overslop_detach(GAME); }
METHOD(void, foreground)(JNIEnv *env, jclass cls, jlong handle, jboolean on) { overslop_foreground(GAME, on); }
METHOD(void, touch)(JNIEnv *env, jclass cls, jlong handle, jint id, jint phase, jfloat x, jfloat y) {
    overslop_touch(GAME, id, phase, x, y);
}
METHOD(void, back)(JNIEnv *env, jclass cls, jlong handle) { overslop_back(GAME); }
METHOD(void, frame)(JNIEnv *env, jclass cls, jlong handle, jlong stamp) { overslop_frame(GAME, stamp); }
METHOD(jlong, settings)(JNIEnv *env, jclass cls, jlong handle) { return overslop_preferences(GAME); }
METHOD(jboolean, hasRun)(JNIEnv *env, jclass cls, jlong handle) { return overslop_has_run(GAME); }
METHOD(jlong, frames)(JNIEnv *env, jclass cls, jlong handle) { return overslop_frames(GAME); }
METHOD(jint, status)(JNIEnv *env, jclass cls, jlong handle) { return overslop_status(GAME); }
METHOD(jstring, message)(JNIEnv *env, jclass cls, jlong handle) {
    char text[1024] = {0};
    overslop_message(GAME, text, sizeof text);
    return (*env)->NewStringUTF(env, text);
}
METHOD(void, samples)(JNIEnv *env, jclass cls, jlong handle, jobject pcm) {
    float *data = (*env)->GetDirectBufferAddress(env, pcm);
    jlong bytes = (*env)->GetDirectBufferCapacity(env, pcm);
    if (data && bytes > 0) overslop_samples(GAME, data, bytes / (2 * sizeof(float)));
}
METHOD(void, destroy)(JNIEnv *env, jclass cls, jlong handle) { overslop_destroy(GAME); }
