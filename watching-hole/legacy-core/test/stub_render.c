/* Recovered test seam. The original archive referenced this translation unit
 * without shipping it. Capture the request before the next call to kas_step.
 * No pixels or game decisions are fabricated here. The separate smoke test
 * links the real renderer, as does the browser proof. */
#include "../core/scene.h"
#include "../core/state.h"
#include "../core/util.h"

kas_scene stub_last;
char stub_caption[KAS_CAP_BYTES];
unsigned stub_calls;
static char stub_page[KAS_PAGE_BYTES];
static char stub_stamp[32];

static const char *capture(char *dst, size_t size, const char *src)
{
    kas_strcpy(dst, size, src ? src : "");
    return src ? dst : NULL;
}

void kas_scene_render(uint8_t *fb, const kas_scene *sc)
{
    (void)fb;
    ++stub_calls;
    stub_last = *sc;
    stub_last.caption = capture(stub_caption, sizeof stub_caption, sc->caption);
    stub_last.page = capture(stub_page, sizeof stub_page, sc->page);
    stub_last.stamp = capture(stub_stamp, sizeof stub_stamp, sc->stamp);
}
