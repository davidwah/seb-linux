#ifndef SEB_CEF_SHIM_H
#define SEB_CEF_SHIM_H

#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    const char* start_url;
    const char* quit_url;
    const char* cache_path;
    bool fullscreen;
    bool allow_devtools;
    bool headless_smoke_exit;
} SebCefConfig;

typedef void (*SebQuitCallback)(void* user_data, const char* reason);

/// Menginisialisasi dan menjalankan loop CEF (atau fallback stub jika CEF_ROOT belum terpasang).
/// Mengembalikan 0 jika keluar dengan bersih, non-zero jika inisialisasi gagal.
int seb_cef_run(const SebCefConfig* config, SebQuitCallback on_quit, void* user_data);

/// Meminta penutupan browser secara aman (aman dipanggil dari signal handler / thread lain).
void seb_cef_request_quit(void);

/// Mengembalikan true jika dikompilasi dengan CEF Linux asli (`SEB_WITH_CEF`).
bool seb_cef_is_native_enabled(void);

#ifdef __cplusplus
}
#endif

#endif // SEB_CEF_SHIM_H
