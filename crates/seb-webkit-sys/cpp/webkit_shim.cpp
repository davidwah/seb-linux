#include "webkit_shim.h"

#include <atomic>
#include <cstring>
#include <dlfcn.h>
#include <mutex>
#include <string>

namespace {

std::atomic<bool> g_quit_requested{false};

using GCallback = void (*)(void);
using GSourceFunc = int (*)(void*);

struct ApiTable {
    bool loaded = false;

    // GLib
    void* (*g_main_loop_new)(void* context, int is_running) = nullptr;
    void (*g_main_loop_run)(void* loop) = nullptr;
    void (*g_main_loop_quit)(void* loop) = nullptr;
    void (*g_main_loop_unref)(void* loop) = nullptr;
    unsigned int (*g_timeout_add)(unsigned int interval, GSourceFunc fn, void* data) = nullptr;

    // GObject
    void* (*g_object_new)(unsigned long object_type, const char* first_prop, ...) = nullptr;
    void (*g_object_unref)(void* obj) = nullptr;
    unsigned long (*g_signal_connect_data)(
        void* instance,
        const char* detailed_signal,
        GCallback c_handler,
        void* data,
        void* destroy_data,
        int connect_flags) = nullptr;

    // GTK4
    int (*gtk_init_check)(void) = nullptr;
    void* (*gtk_window_new)(void) = nullptr;
    void (*gtk_window_set_title)(void* window, const char* title) = nullptr;
    void (*gtk_window_set_default_size)(void* window, int width, int height) = nullptr;
    void (*gtk_window_fullscreen)(void* window) = nullptr;
    void (*gtk_window_set_decorated)(void* window, int setting) = nullptr;
    void (*gtk_window_set_deletable)(void* window, int setting) = nullptr;
    void (*gtk_window_set_child)(void* window, void* child) = nullptr;
    void (*gtk_window_present)(void* window) = nullptr;
    void (*gtk_window_destroy)(void* window) = nullptr;
    void (*gtk_widget_set_hexpand)(void* widget, int expand) = nullptr;
    void (*gtk_widget_set_vexpand)(void* widget, int expand) = nullptr;
    void* (*gtk_event_controller_key_new)(void) = nullptr;
    void (*gtk_event_controller_set_propagation_phase)(void* controller, int phase) = nullptr;
    void (*gtk_widget_add_controller)(void* widget, void* controller) = nullptr;

    // WebKitGTK 6.0
    unsigned long (*webkit_web_view_get_type)(void) = nullptr;
    void* (*webkit_network_session_new_ephemeral)(void) = nullptr;
    void (*webkit_web_view_load_uri)(void* web_view, const char* uri) = nullptr;
    void* (*webkit_web_view_get_settings)(void* web_view) = nullptr;
    void (*webkit_settings_set_enable_developer_extras)(void* settings, int enabled) = nullptr;
    void (*webkit_settings_set_enable_back_forward_navigation_gestures)(void* settings, int enabled) = nullptr;
    void (*webkit_settings_set_user_agent_with_application_details)(
        void* settings,
        const char* app_name,
        const char* app_version) = nullptr;
    void* (*webkit_navigation_policy_decision_get_navigation_action)(void* decision) = nullptr;
    void* (*webkit_navigation_action_get_request)(void* action) = nullptr;
    const char* (*webkit_uri_request_get_uri)(void* request) = nullptr;
    void (*webkit_policy_decision_ignore)(void* decision) = nullptr;
};

ApiTable g_api;
std::once_flag g_load_once;

template <typename Fn>
bool bind_sym(void* handle, const char* name, Fn& out) {
    void* sym = dlsym(handle, name);
    if (!sym) {
        return false;
    }
    out = reinterpret_cast<Fn>(sym);
    return true;
}

void init_api_table() {
    void* h_glib = dlopen("libglib-2.0.so.0", RTLD_LAZY | RTLD_GLOBAL);
    void* h_gobj = dlopen("libgobject-2.0.so.0", RTLD_LAZY | RTLD_GLOBAL);
    void* h_gtk = dlopen("libgtk-4.so.1", RTLD_LAZY | RTLD_GLOBAL);
    void* h_wk = dlopen("libwebkitgtk-6.0.so.4", RTLD_LAZY | RTLD_GLOBAL);

    if (!h_glib || !h_gobj || !h_gtk || !h_wk) {
        g_api.loaded = false;
        return;
    }

    bool ok = true;
    ok = ok && bind_sym(h_glib, "g_main_loop_new", g_api.g_main_loop_new);
    ok = ok && bind_sym(h_glib, "g_main_loop_run", g_api.g_main_loop_run);
    ok = ok && bind_sym(h_glib, "g_main_loop_quit", g_api.g_main_loop_quit);
    ok = ok && bind_sym(h_glib, "g_main_loop_unref", g_api.g_main_loop_unref);
    ok = ok && bind_sym(h_glib, "g_timeout_add", g_api.g_timeout_add);

    ok = ok && bind_sym(h_gobj, "g_object_new", g_api.g_object_new);
    ok = ok && bind_sym(h_gobj, "g_object_unref", g_api.g_object_unref);
    ok = ok && bind_sym(h_gobj, "g_signal_connect_data", g_api.g_signal_connect_data);

    ok = ok && bind_sym(h_gtk, "gtk_init_check", g_api.gtk_init_check);
    ok = ok && bind_sym(h_gtk, "gtk_window_new", g_api.gtk_window_new);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_title", g_api.gtk_window_set_title);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_default_size", g_api.gtk_window_set_default_size);
    ok = ok && bind_sym(h_gtk, "gtk_window_fullscreen", g_api.gtk_window_fullscreen);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_decorated", g_api.gtk_window_set_decorated);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_deletable", g_api.gtk_window_set_deletable);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_child", g_api.gtk_window_set_child);
    ok = ok && bind_sym(h_gtk, "gtk_window_present", g_api.gtk_window_present);
    ok = ok && bind_sym(h_gtk, "gtk_window_destroy", g_api.gtk_window_destroy);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_hexpand", g_api.gtk_widget_set_hexpand);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_vexpand", g_api.gtk_widget_set_vexpand);
    ok = ok && bind_sym(h_gtk, "gtk_event_controller_key_new", g_api.gtk_event_controller_key_new);
    ok = ok && bind_sym(
        h_gtk,
        "gtk_event_controller_set_propagation_phase",
        g_api.gtk_event_controller_set_propagation_phase);
    ok = ok && bind_sym(h_gtk, "gtk_widget_add_controller", g_api.gtk_widget_add_controller);

    ok = ok && bind_sym(h_wk, "webkit_web_view_get_type", g_api.webkit_web_view_get_type);
    ok = ok && bind_sym(h_wk, "webkit_network_session_new_ephemeral", g_api.webkit_network_session_new_ephemeral);
    ok = ok && bind_sym(h_wk, "webkit_web_view_load_uri", g_api.webkit_web_view_load_uri);
    ok = ok && bind_sym(h_wk, "webkit_web_view_get_settings", g_api.webkit_web_view_get_settings);
    ok = ok && bind_sym(
        h_wk,
        "webkit_settings_set_enable_developer_extras",
        g_api.webkit_settings_set_enable_developer_extras);
    ok = ok && bind_sym(
        h_wk,
        "webkit_settings_set_enable_back_forward_navigation_gestures",
        g_api.webkit_settings_set_enable_back_forward_navigation_gestures);
    ok = ok && bind_sym(
        h_wk,
        "webkit_settings_set_user_agent_with_application_details",
        g_api.webkit_settings_set_user_agent_with_application_details);
    ok = ok && bind_sym(
        h_wk,
        "webkit_navigation_policy_decision_get_navigation_action",
        g_api.webkit_navigation_policy_decision_get_navigation_action);
    ok = ok && bind_sym(h_wk, "webkit_navigation_action_get_request", g_api.webkit_navigation_action_get_request);
    ok = ok && bind_sym(h_wk, "webkit_uri_request_get_uri", g_api.webkit_uri_request_get_uri);
    ok = ok && bind_sym(h_wk, "webkit_policy_decision_ignore", g_api.webkit_policy_decision_ignore);

    g_api.loaded = ok;
}

std::string strip_trailing_slash(const std::string& url) {
    if (url.size() > 1 && url.back() == '/') {
        return url.substr(0, url.size() - 1);
    }
    return url;
}

bool urls_match_quit(const char* current_c, const std::string& quit_url) {
    if (!current_c || quit_url.empty()) {
        return false;
    }
    return strip_trailing_slash(current_c) == strip_trailing_slash(quit_url);
}

struct SessionCtx {
    void* loop = nullptr;
    void* window = nullptr;
    std::string quit_url;
    std::string quit_reason;
    bool allow_quit = true;
    bool allow_devtools = false;
    bool window_destroyed = false;
};

int on_close_request(void* /*window*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (!ctx->allow_quit) {
        // Blokir penutupan jendela (mis. Alt+F4 atau tombol close) saat allowQuit == false.
        return 1;
    }
    ctx->window_destroyed = true;
    if (ctx->quit_reason.empty()) {
        ctx->quit_reason = "window_closed";
    }
    g_api.g_main_loop_quit(ctx->loop);
    return 0;
}

int on_context_menu(void* /*webview*/, void* /*menu*/, void* /*hit_test*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    // Kembalikan TRUE (1) untuk mencegah menu klik kanan muncul saat DevTools tidak diizinkan.
    return ctx->allow_devtools ? 0 : 1;
}

void* on_create_popup(void* /*webview*/, void* /*nav_action*/, void* /*data*/) {
    // Blokir semua pembuatan jendela popup eksternal (window.open).
    return nullptr;
}

int on_decide_policy(void* /*webview*/, void* decision, int decision_type, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    // WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION = 0, NEW_WINDOW_ACTION = 1
    if (decision_type == 0 || decision_type == 1) {
        void* action = g_api.webkit_navigation_policy_decision_get_navigation_action(decision);
        if (action) {
            void* req = g_api.webkit_navigation_action_get_request(action);
            if (req) {
                const char* uri = g_api.webkit_uri_request_get_uri(req);
                if (urls_match_quit(uri, ctx->quit_url)) {
                    g_api.webkit_policy_decision_ignore(decision);
                    ctx->quit_reason = "quitURL";
                    g_quit_requested.store(true);
                    return 1;
                }
            }
        }
        if (decision_type == 1) {
            // Blokir navigasi target="_blank" yang memaksa jendela baru.
            g_api.webkit_policy_decision_ignore(decision);
            return 1;
        }
    }
    return 0;
}

int on_key_pressed(
    void* /*controller*/,
    unsigned int keyval,
    unsigned int /*keycode*/,
    unsigned int state,
    void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    constexpr unsigned int GDK_SHIFT_MASK = 1u << 0;
    constexpr unsigned int GDK_CONTROL_MASK = 1u << 2;
    constexpr unsigned int GDK_KEY_F12 = 0xffc9;

    const bool ctrl = (state & GDK_CONTROL_MASK) != 0;
    const bool shift = (state & GDK_SHIFT_MASK) != 0;

    if (!ctx->allow_devtools) {
        // Blokir F12, Ctrl+Shift+I, Ctrl+Shift+J, dan Ctrl+U (view-source)
        if (keyval == GDK_KEY_F12) {
            return 1;
        }
        if (ctrl && shift && (keyval == 'I' || keyval == 'i' || keyval == 'J' || keyval == 'j')) {
            return 1;
        }
        if (ctrl && !shift && (keyval == 'U' || keyval == 'u')) {
            return 1;
        }
    }

    // Ctrl+Q untuk keluar secara aman jika allow_quit == true (dan diblokir jika false)
    if (ctrl && !shift && (keyval == 'Q' || keyval == 'q')) {
        if (ctx->allow_quit) {
            ctx->quit_reason = "shortcut_ctrl_q";
            g_quit_requested.store(true);
        }
        return 1;
    }

    return 0;
}

int on_poll_quit_timer(void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (g_quit_requested.load()) {
        if (ctx->quit_reason.empty()) {
            ctx->quit_reason = "signal_or_request";
        }
        if (!ctx->window_destroyed && ctx->window) {
            g_api.gtk_window_destroy(ctx->window);
            ctx->window_destroyed = true;
        }
        g_api.g_main_loop_quit(ctx->loop);
        return 0; // G_SOURCE_REMOVE
    }
    return 1; // G_SOURCE_CONTINUE
}

int on_auto_close_timer(void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->quit_reason.empty()) {
        ctx->quit_reason = "auto_close_timer";
    }
    g_quit_requested.store(true);
    return 0; // G_SOURCE_REMOVE
}

} // namespace

extern "C" bool seb_webkit_is_available(void) {
    std::call_once(g_load_once, init_api_table);
    return g_api.loaded;
}

extern "C" void seb_webkit_request_quit(void) {
    g_quit_requested.store(true);
}

extern "C" int seb_webkit_run(
    const SebWebkitConfig* config,
    SebWebkitQuitCallback on_quit,
    void* user_data) {
    if (!config || !config->start_url || std::strlen(config->start_url) == 0) {
        return 1;
    }
    g_quit_requested.store(false);

    if (!seb_webkit_is_available()) {
        return 2;
    }

    if (config->headless_smoke_exit) {
        if (on_quit) {
            on_quit(user_data, "headless_smoke_exit");
        }
        return 0;
    }

    if (g_api.gtk_init_check() == 0) {
        return 3;
    }

    SessionCtx ctx;
    ctx.loop = g_api.g_main_loop_new(nullptr, 0);
    ctx.quit_url = config->quit_url ? config->quit_url : "";
    ctx.allow_quit = config->allow_quit;
    ctx.allow_devtools = config->allow_devtools;

    void* session = g_api.webkit_network_session_new_ephemeral();
    void* window = g_api.gtk_window_new();
    ctx.window = window;

    g_api.gtk_window_set_title(window, "Safe Exam Browser");
    g_api.gtk_window_set_deletable(window, config->allow_quit ? 1 : 0);

    if (config->fullscreen) {
        g_api.gtk_window_set_decorated(window, 0);
        g_api.gtk_window_fullscreen(window);
    } else {
        g_api.gtk_window_set_decorated(window, 1);
        g_api.gtk_window_set_default_size(window, 1280, 800);
    }

    unsigned long wk_type = g_api.webkit_web_view_get_type();
    void* webview = g_api.g_object_new(
        wk_type,
        "network-session",
        session,
        static_cast<const char*>(nullptr));

    g_api.gtk_widget_set_hexpand(webview, 1);
    g_api.gtk_widget_set_vexpand(webview, 1);

    void* settings = g_api.webkit_web_view_get_settings(webview);
    if (settings) {
        g_api.webkit_settings_set_enable_developer_extras(settings, config->allow_devtools ? 1 : 0);
        g_api.webkit_settings_set_enable_back_forward_navigation_gestures(settings, 0);
        g_api.webkit_settings_set_user_agent_with_application_details(settings, "SEB", "0.2.0");
    }

    g_api.g_signal_connect_data(
        window,
        "close-request",
        reinterpret_cast<GCallback>(on_close_request),
        &ctx,
        nullptr,
        0);
    g_api.g_signal_connect_data(
        webview,
        "context-menu",
        reinterpret_cast<GCallback>(on_context_menu),
        &ctx,
        nullptr,
        0);
    g_api.g_signal_connect_data(
        webview,
        "create",
        reinterpret_cast<GCallback>(on_create_popup),
        &ctx,
        nullptr,
        0);
    g_api.g_signal_connect_data(
        webview,
        "decide-policy",
        reinterpret_cast<GCallback>(on_decide_policy),
        &ctx,
        nullptr,
        0);

    void* key_ctrl = g_api.gtk_event_controller_key_new();
    // GTK_PHASE_CAPTURE = 1 agar F12 / Ctrl+Shift+I / Ctrl+Q dicegat sebelum WebView
    g_api.gtk_event_controller_set_propagation_phase(key_ctrl, 1);
    g_api.g_signal_connect_data(
        key_ctrl,
        "key-pressed",
        reinterpret_cast<GCallback>(on_key_pressed),
        &ctx,
        nullptr,
        0);
    g_api.gtk_widget_add_controller(window, key_ctrl);

    g_api.gtk_window_set_child(window, webview);
    g_api.webkit_web_view_load_uri(webview, config->start_url);
    g_api.gtk_window_present(window);

    g_api.g_timeout_add(50, on_poll_quit_timer, &ctx);
    if (config->auto_close_ms > 0) {
        g_api.g_timeout_add(config->auto_close_ms, on_auto_close_timer, &ctx);
    }

    g_api.g_main_loop_run(ctx.loop);

    if (!ctx.window_destroyed && ctx.window) {
        g_api.gtk_window_destroy(ctx.window);
        ctx.window_destroyed = true;
    }
    if (session) {
        g_api.g_object_unref(session);
    }
    g_api.g_main_loop_unref(ctx.loop);

    if (on_quit) {
        const char* reason = ctx.quit_reason.empty() ? "normal_exit" : ctx.quit_reason.c_str();
        on_quit(user_data, reason);
    }
    return 0;
}
