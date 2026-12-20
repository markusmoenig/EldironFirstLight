#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
typedef enum : uint32_t {
    FLNone, FLNew, FLOpen, FLSave, FLCopy, FLPaste, FLSearch, FLRename, FLLospec, FLGuide, FLSaveAs, FLBlank
} FLCommand;

void *fl_create(void *layer);
void fl_destroy(void *host);
void fl_render(void *host, uint32_t width, uint32_t height, float scale);
FLCommand fl_pointer(void *host, uint32_t phase, float x, float y);
FLCommand fl_shortcut(void *host, uint32_t key, bool shift);
void fl_scroll(void *host, float x, float y, float dx, float dy, bool precise, bool zoom);
void fl_magnify(void *host, float x, float y, float factor);
// phase 0 is text input, 1 is key down, 2 is key up.
void fl_key(void *host, const char *key, uint32_t phase);
bool fl_editing(void *host);
const char *fl_selection(void *host);
void fl_insert_text(void *host, const char *text);
const char *fl_input(void *host);
void fl_commit_input(void *host, const char *text);
void fl_clear_keys(void *host);
bool fl_dirty(void *host);
void fl_reset(void *host, bool blank);
void fl_saved(void *host);
const uint8_t *fl_bytes(void *host, bool image, size_t *length);
bool fl_read(void *host, bool image, const uint8_t *bytes, size_t length);
