#ifndef SEB_WEBKIT_SHIM_H
#define SEB_WEBKIT_SHIM_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef bool (*SebVerifyPasswordCallback)(void* user_data, const char* candidate_password);
typedef void (*SebWebkitQuitCallback)(void* user_data, const char* reason);
typedef void (*SebWifiSummaryFn)(char* icon_buf, size_t icon_cap, char* label_buf, size_t label_cap);
typedef bool (*SebWifiScanFn)(bool force_rescan, char* out_buf, size_t out_cap);
typedef bool (*SebWifiConnectFn)(const char* ssid, const char* password, char* msg_buf, size_t msg_cap);

typedef struct {
    const char* start_url;
    const char* quit_url;
    bool fullscreen;
    bool allow_quit;
    bool require_quit_password;
    bool allow_devtools;
    bool allow_reload;
    bool show_reload_button;
    bool show_taskbar;
    bool show_time;
    bool allow_wlan;
    bool open_new_window_in_same;
    bool headless_smoke_exit;
    uint32_t auto_close_ms;
    SebWifiSummaryFn wifi_summary_fn;
    SebWifiScanFn wifi_scan_fn;
    SebWifiConnectFn wifi_connect_fn;
} SebWebkitConfig;

/// Mengecek ketersediaan `libgtk-4.so.1` dan `libwebkitgtk-6.0.so.4`.
bool seb_webkit_is_available(void);

/// Menjalankan jendela browser GTK4 + WebKitGTK 6.0 dengan footer bar & dialog keamanan.
int seb_webkit_run(
    const SebWebkitConfig* config,
    SebVerifyPasswordCallback verify_password,
    SebWebkitQuitCallback on_quit,
    void* user_data);

/// Meminta penutupan jendela browser secara aman (untuk signal handler OS).
void seb_webkit_request_quit(void);

#ifdef __cplusplus
}
#endif

#endif // SEB_WEBKIT_SHIM_H
