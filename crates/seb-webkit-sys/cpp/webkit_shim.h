#ifndef SEB_WEBKIT_SHIM_H
#define SEB_WEBKIT_SHIM_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    const char* start_url;
    const char* quit_url;
    bool fullscreen;
    bool allow_quit;
    bool allow_devtools;
    bool headless_smoke_exit;
    uint32_t auto_close_ms;
} SebWebkitConfig;

typedef void (*SebWebkitQuitCallback)(void* user_data, const char* reason);

/// Mengecek apakah runtime shared libraries GTK4 (`libgtk-4.so.1`) dan
/// WebKitGTK 6.0 (`libwebkitgtk-6.0.so.4`) tersedia dan simbol intinya lengkap.
bool seb_webkit_is_available(void);

/// Menjalankan jendela browser GTK4 + WebKitGTK 6.0.
/// Mengembalikan:
///   0 = selesai dengan bersih
///   1 = konfigurasi tidak valid
///   2 = library GTK4 / WebKitGTK 6.0 tidak ditemukan di sistem
///   3 = gagal menginisialisasi display Wayland/X11 (`gtk_init_check() == 0`)
int seb_webkit_run(const SebWebkitConfig* config, SebWebkitQuitCallback on_quit, void* user_data);

/// Meminta penutupan jendela browser secara aman (aman dipanggil dari signal handler).
void seb_webkit_request_quit(void);

#ifdef __cplusplus
}
#endif

#endif // SEB_WEBKIT_SHIM_H
