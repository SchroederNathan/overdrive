#pragma once
#include <stdbool.h>
#include <stdint.h>

typedef struct Overslop Overslop;
typedef struct {
    uint32_t width, height;
    float points_w, points_h;
    float left, top, right, bottom;
} OSViewport;

// The UI thread owns the game handle until destroy. Stop audio first. iOS
// keeps its UIView alive through detach. Android transfers an acquired native
// window reference on each attach, including a failed attach.
Overslop *overslop_new(uint32_t entry, uint64_t preferences);
void overslop_destroy(Overslop *);
void overslop_attach(Overslop *, void *window, OSViewport);
void overslop_resize(Overslop *, OSViewport);
void overslop_detach(Overslop *);
void overslop_foreground(Overslop *, bool active);
void overslop_touch(Overslop *, uint64_t id, int phase, float x, float y);
void overslop_back(Overslop *);
void overslop_frame(Overslop *, uint64_t timestamp_ns);
uint64_t overslop_preferences(Overslop *);
uint64_t overslop_frames(Overslop *);
bool overslop_has_run(Overslop *);
// -1 failed, 0 loading, 1 ready, 2 renew the native surface.
int overslop_status(Overslop *);
void overslop_message(Overslop *, char *output, uint32_t capacity);
// The audio callback reads 48 kHz interleaved stereo floats.
void overslop_samples(Overslop *, float *output, uint32_t frames);
