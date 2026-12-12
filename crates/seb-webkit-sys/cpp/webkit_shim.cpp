#include "webkit_shim.h"

#include <atomic>
#include <cstring>
#include <ctime>
#include <dlfcn.h>
#include <memory>
#include <mutex>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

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
    unsigned int (*g_idle_add)(GSourceFunc fn, void* data) = nullptr;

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

    // GTK4 & GDK4
    int (*gtk_init_check)(void) = nullptr;
    void* (*gdk_display_get_default)(void) = nullptr;
    void* (*gtk_css_provider_new)(void) = nullptr;
    void (*gtk_css_provider_load_from_string)(void* provider, const char* css) = nullptr;
    void (*gtk_style_context_add_provider_for_display)(
        void* display,
        void* provider,
        unsigned int priority) = nullptr;

    void* (*gtk_window_new)(void) = nullptr;
    void (*gtk_window_set_title)(void* window, const char* title) = nullptr;
    void (*gtk_window_set_default_size)(void* window, int width, int height) = nullptr;
    void (*gtk_window_fullscreen)(void* window) = nullptr;
    void (*gtk_window_set_decorated)(void* window, int setting) = nullptr;
    void (*gtk_window_set_deletable)(void* window, int setting) = nullptr;
    void (*gtk_window_set_resizable)(void* window, int setting) = nullptr;
    void (*gtk_window_set_transient_for)(void* window, void* parent) = nullptr;
    void (*gtk_window_set_modal)(void* window, int modal) = nullptr;
    void (*gtk_window_set_child)(void* window, void* child) = nullptr;
    void (*gtk_window_present)(void* window) = nullptr;
    void (*gtk_window_destroy)(void* window) = nullptr;

    void* (*gtk_box_new)(int orientation, int spacing) = nullptr;
    void (*gtk_box_append)(void* box, void* child) = nullptr;
    void (*gtk_box_remove)(void* box, void* child) = nullptr;
    void* (*gtk_separator_new)(int orientation) = nullptr;
    void* (*gtk_widget_get_first_child)(void* widget) = nullptr;
    void (*gtk_widget_set_hexpand)(void* widget, int expand) = nullptr;
    void (*gtk_widget_set_vexpand)(void* widget, int expand) = nullptr;
    void (*gtk_widget_set_visible)(void* widget, int visible) = nullptr;
    void (*gtk_widget_set_sensitive)(void* widget, int sensitive) = nullptr;
    void (*gtk_widget_set_size_request)(void* widget, int width, int height) = nullptr;
    void (*gtk_widget_set_margin_start)(void* widget, int margin) = nullptr;
    void (*gtk_widget_set_margin_end)(void* widget, int margin) = nullptr;
    void (*gtk_widget_set_margin_top)(void* widget, int margin) = nullptr;
    void (*gtk_widget_set_margin_bottom)(void* widget, int margin) = nullptr;
    void (*gtk_widget_add_css_class)(void* widget, const char* css_class) = nullptr;
    void (*gtk_widget_remove_css_class)(void* widget, const char* css_class) = nullptr;
    int (*gtk_widget_grab_focus)(void* widget) = nullptr;

    void* (*gtk_label_new)(const char* str) = nullptr;
    void (*gtk_label_set_text)(void* label, const char* str) = nullptr;
    void (*gtk_label_set_xalign)(void* label, float xalign) = nullptr;
    void (*gtk_label_set_wrap)(void* label, int wrap) = nullptr;

    void* (*gtk_image_new_from_icon_name)(const char* icon_name) = nullptr;
    void (*gtk_image_set_from_icon_name)(void* image, const char* icon_name) = nullptr;

    void* (*gtk_button_new)(void) = nullptr;
    void* (*gtk_button_new_with_label)(const char* label) = nullptr;
    void (*gtk_button_set_child)(void* button, void* child) = nullptr;

    void* (*gtk_menu_button_new)(void) = nullptr;
    void (*gtk_menu_button_set_child)(void* menu_button, void* child) = nullptr;
    void (*gtk_menu_button_set_popover)(void* menu_button, void* popover) = nullptr;

    void* (*gtk_popover_new)(void) = nullptr;
    void (*gtk_popover_set_child)(void* popover, void* child) = nullptr;
    void (*gtk_popover_popdown)(void* popover) = nullptr;

    void* (*gtk_scrolled_window_new)(void) = nullptr;
    void (*gtk_scrolled_window_set_child)(void* scrolled, void* child) = nullptr;
    void (*gtk_scrolled_window_set_min_content_height)(void* scrolled, int height) = nullptr;

    void* (*gtk_password_entry_new)(void) = nullptr;
    void (*gtk_password_entry_set_show_peek_icon)(void* entry, int setting) = nullptr;
    const char* (*gtk_editable_get_text)(void* editable) = nullptr;
    void (*gtk_editable_set_text)(void* editable, const char* text) = nullptr;

    void* (*gtk_event_controller_key_new)(void) = nullptr;
    void (*gtk_event_controller_set_propagation_phase)(void* controller, int phase) = nullptr;
    void (*gtk_widget_add_controller)(void* widget, void* controller) = nullptr;

    // WebKitGTK 6.0
    unsigned long (*webkit_web_view_get_type)(void) = nullptr;
    void* (*webkit_network_session_new_ephemeral)(void) = nullptr;
    void (*webkit_web_view_load_uri)(void* web_view, const char* uri) = nullptr;
    void (*webkit_web_view_reload)(void* web_view) = nullptr;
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
    ok = ok && bind_sym(h_glib, "g_idle_add", g_api.g_idle_add);

    ok = ok && bind_sym(h_gobj, "g_object_new", g_api.g_object_new);
    ok = ok && bind_sym(h_gobj, "g_object_unref", g_api.g_object_unref);
    ok = ok && bind_sym(h_gobj, "g_signal_connect_data", g_api.g_signal_connect_data);

    ok = ok && bind_sym(h_gtk, "gtk_init_check", g_api.gtk_init_check);
    ok = ok && bind_sym(h_gtk, "gdk_display_get_default", g_api.gdk_display_get_default);
    ok = ok && bind_sym(h_gtk, "gtk_css_provider_new", g_api.gtk_css_provider_new);
    ok = ok && bind_sym(h_gtk, "gtk_css_provider_load_from_string", g_api.gtk_css_provider_load_from_string);
    ok = ok && bind_sym(
        h_gtk,
        "gtk_style_context_add_provider_for_display",
        g_api.gtk_style_context_add_provider_for_display);

    ok = ok && bind_sym(h_gtk, "gtk_window_new", g_api.gtk_window_new);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_title", g_api.gtk_window_set_title);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_default_size", g_api.gtk_window_set_default_size);
    ok = ok && bind_sym(h_gtk, "gtk_window_fullscreen", g_api.gtk_window_fullscreen);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_decorated", g_api.gtk_window_set_decorated);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_deletable", g_api.gtk_window_set_deletable);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_resizable", g_api.gtk_window_set_resizable);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_transient_for", g_api.gtk_window_set_transient_for);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_modal", g_api.gtk_window_set_modal);
    ok = ok && bind_sym(h_gtk, "gtk_window_set_child", g_api.gtk_window_set_child);
    ok = ok && bind_sym(h_gtk, "gtk_window_present", g_api.gtk_window_present);
    ok = ok && bind_sym(h_gtk, "gtk_window_destroy", g_api.gtk_window_destroy);

    ok = ok && bind_sym(h_gtk, "gtk_box_new", g_api.gtk_box_new);
    ok = ok && bind_sym(h_gtk, "gtk_box_append", g_api.gtk_box_append);
    ok = ok && bind_sym(h_gtk, "gtk_box_remove", g_api.gtk_box_remove);
    ok = ok && bind_sym(h_gtk, "gtk_separator_new", g_api.gtk_separator_new);
    ok = ok && bind_sym(h_gtk, "gtk_widget_get_first_child", g_api.gtk_widget_get_first_child);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_hexpand", g_api.gtk_widget_set_hexpand);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_vexpand", g_api.gtk_widget_set_vexpand);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_visible", g_api.gtk_widget_set_visible);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_sensitive", g_api.gtk_widget_set_sensitive);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_size_request", g_api.gtk_widget_set_size_request);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_margin_start", g_api.gtk_widget_set_margin_start);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_margin_end", g_api.gtk_widget_set_margin_end);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_margin_top", g_api.gtk_widget_set_margin_top);
    ok = ok && bind_sym(h_gtk, "gtk_widget_set_margin_bottom", g_api.gtk_widget_set_margin_bottom);
    ok = ok && bind_sym(h_gtk, "gtk_widget_add_css_class", g_api.gtk_widget_add_css_class);
    ok = ok && bind_sym(h_gtk, "gtk_widget_remove_css_class", g_api.gtk_widget_remove_css_class);
    ok = ok && bind_sym(h_gtk, "gtk_widget_grab_focus", g_api.gtk_widget_grab_focus);

    ok = ok && bind_sym(h_gtk, "gtk_label_new", g_api.gtk_label_new);
    ok = ok && bind_sym(h_gtk, "gtk_label_set_text", g_api.gtk_label_set_text);
    ok = ok && bind_sym(h_gtk, "gtk_label_set_xalign", g_api.gtk_label_set_xalign);
    ok = ok && bind_sym(h_gtk, "gtk_label_set_wrap", g_api.gtk_label_set_wrap);

    ok = ok && bind_sym(h_gtk, "gtk_image_new_from_icon_name", g_api.gtk_image_new_from_icon_name);
    ok = ok && bind_sym(h_gtk, "gtk_image_set_from_icon_name", g_api.gtk_image_set_from_icon_name);

    ok = ok && bind_sym(h_gtk, "gtk_button_new", g_api.gtk_button_new);
    ok = ok && bind_sym(h_gtk, "gtk_button_new_with_label", g_api.gtk_button_new_with_label);
    ok = ok && bind_sym(h_gtk, "gtk_button_set_child", g_api.gtk_button_set_child);

    ok = ok && bind_sym(h_gtk, "gtk_menu_button_new", g_api.gtk_menu_button_new);
    ok = ok && bind_sym(h_gtk, "gtk_menu_button_set_child", g_api.gtk_menu_button_set_child);
    ok = ok && bind_sym(h_gtk, "gtk_menu_button_set_popover", g_api.gtk_menu_button_set_popover);

    ok = ok && bind_sym(h_gtk, "gtk_popover_new", g_api.gtk_popover_new);
    ok = ok && bind_sym(h_gtk, "gtk_popover_set_child", g_api.gtk_popover_set_child);
    ok = ok && bind_sym(h_gtk, "gtk_popover_popdown", g_api.gtk_popover_popdown);

    ok = ok && bind_sym(h_gtk, "gtk_scrolled_window_new", g_api.gtk_scrolled_window_new);
    ok = ok && bind_sym(h_gtk, "gtk_scrolled_window_set_child", g_api.gtk_scrolled_window_set_child);
    ok = ok && bind_sym(
        h_gtk,
        "gtk_scrolled_window_set_min_content_height",
        g_api.gtk_scrolled_window_set_min_content_height);

    ok = ok && bind_sym(h_gtk, "gtk_password_entry_new", g_api.gtk_password_entry_new);
    ok = ok && bind_sym(
        h_gtk,
        "gtk_password_entry_set_show_peek_icon",
        g_api.gtk_password_entry_set_show_peek_icon);
    ok = ok && bind_sym(h_gtk, "gtk_editable_get_text", g_api.gtk_editable_get_text);
    ok = ok && bind_sym(h_gtk, "gtk_editable_set_text", g_api.gtk_editable_set_text);

    ok = ok && bind_sym(h_gtk, "gtk_event_controller_key_new", g_api.gtk_event_controller_key_new);
    ok = ok && bind_sym(
        h_gtk,
        "gtk_event_controller_set_propagation_phase",
        g_api.gtk_event_controller_set_propagation_phase);
    ok = ok && bind_sym(h_gtk, "gtk_widget_add_controller", g_api.gtk_widget_add_controller);

    ok = ok && bind_sym(h_wk, "webkit_web_view_get_type", g_api.webkit_web_view_get_type);
    ok = ok && bind_sym(h_wk, "webkit_network_session_new_ephemeral", g_api.webkit_network_session_new_ephemeral);
    ok = ok && bind_sym(h_wk, "webkit_web_view_load_uri", g_api.webkit_web_view_load_uri);
    ok = ok && bind_sym(h_wk, "webkit_web_view_reload", g_api.webkit_web_view_reload);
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

constexpr int GTK_ORIENTATION_HORIZONTAL = 0;
constexpr int GTK_ORIENTATION_VERTICAL = 1;
constexpr unsigned int GTK_STYLE_PROVIDER_PRIORITY_APPLICATION = 600;

const char* SEB_FOOTER_CSS = R"CSS(
.seb-footer {
  background-color: #1b1f24;
  color: #f0f6fc;
  border-top: 1px solid #30363d;
  padding: 5px 12px;
  min-height: 36px;
}
.seb-brand {
  color: #8b949e;
  font-weight: 700;
  font-size: 12px;
}
.seb-clock {
  color: #e6edf3;
  font-weight: 600;
  font-size: 13px;
}
.seb-footer > button,
.seb-footer menubutton > button {
  background-image: none;
  background-color: #21262d;
  color: #f0f6fc;
  border: 1px solid #30363d;
  border-radius: 5px;
  padding: 4px 10px;
  font-weight: 600;
  font-size: 12px;
}
.seb-footer > button:hover,
.seb-footer menubutton > button:hover {
  background-color: #30363d;
}
.seb-footer > button.seb-quit-btn {
  background-color: #b62324;
  border-color: #da3633;
  color: #ffffff;
}
.seb-footer > button.seb-quit-btn:hover {
  background-color: #da3633;
}
.seb-error-text {
  color: #cf222e;
  font-weight: 600;
  font-size: 12px;
}
.seb-ok-text {
  color: #1a7f37;
  font-weight: 600;
  font-size: 12px;
}
)CSS";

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

std::string current_clock_hhmm() {
    std::time_t now = std::time(nullptr);
    std::tm local_tm{};
    localtime_r(&now, &local_tm);
    char buf[16];
    std::snprintf(buf, sizeof(buf), "%02d:%02d", local_tm.tm_hour, local_tm.tm_min);
    return std::string(buf);
}

void* make_icon_label_box(const char* icon_name, const char* text, void** out_img = nullptr, void** out_lbl = nullptr) {
    void* box = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
    void* img = g_api.gtk_image_new_from_icon_name(icon_name);
    void* lbl = g_api.gtk_label_new(text);
    g_api.gtk_box_append(box, img);
    g_api.gtk_box_append(box, lbl);
    if (out_img) *out_img = img;
    if (out_lbl) *out_lbl = lbl;
    return box;
}

void set_margins(void* widget, int top, int bottom, int start, int end) {
    g_api.gtk_widget_set_margin_top(widget, top);
    g_api.gtk_widget_set_margin_bottom(widget, bottom);
    g_api.gtk_widget_set_margin_start(widget, start);
    g_api.gtk_widget_set_margin_end(widget, end);
}

struct SessionCtx;

struct WifiRowBinding {
    SessionCtx* ctx;
    std::string ssid;
    bool secured;
    bool in_use;
};

struct AsyncGuard {
    std::mutex mtx;
    SessionCtx* ctx = nullptr;
};

struct SessionCtx {
    void* loop = nullptr;
    void* window = nullptr;
    void* webview = nullptr;
    std::string quit_url;
    std::string quit_reason;
    bool allow_quit = true;
    bool require_quit_password = false;
    bool allow_devtools = false;
    bool allow_reload = true;
    bool open_new_window_in_same = true;
    bool window_destroyed = false;

    SebVerifyPasswordCallback verify_password_cb = nullptr;
    void* rust_user_data = nullptr;
    SebWifiSummaryFn wifi_summary_fn = nullptr;
    SebWifiScanFn wifi_scan_fn = nullptr;
    SebWifiConnectFn wifi_connect_fn = nullptr;

    // Quit Modal Dialog
    void* quit_dialog = nullptr;
    void* quit_pwd_entry = nullptr;
    void* quit_error_label = nullptr;

    // Footer & Wi-Fi Widgets
    void* clock_label = nullptr;
    void* wifi_footer_img = nullptr;
    void* wifi_footer_lbl = nullptr;
    void* wifi_popover = nullptr;
    void* wifi_list_box = nullptr;
    void* wifi_scan_btn = nullptr;
    void* wifi_selected_box = nullptr;
    void* wifi_selected_lbl = nullptr;
    void* wifi_pwd_entry = nullptr;
    void* wifi_connect_btn = nullptr;
    void* wifi_status_lbl = nullptr;
    std::string selected_ssid;
    bool selected_secured = false;
    std::vector<std::unique_ptr<WifiRowBinding>> wifi_row_bindings;
    std::shared_ptr<AsyncGuard> async_guard;
};

void refresh_footer_network_badge(SessionCtx* ctx) {
    if (!ctx->wifi_footer_img || !ctx->wifi_footer_lbl || !ctx->wifi_summary_fn) {
        return;
    }
    char icon[128] = {0};
    char label[128] = {0};
    ctx->wifi_summary_fn(icon, sizeof(icon), label, sizeof(label));
    g_api.gtk_image_set_from_icon_name(ctx->wifi_footer_img, icon);
    g_api.gtk_label_set_text(ctx->wifi_footer_lbl, label);
}

void clear_box_children(void* box) {
    while (void* child = g_api.gtk_widget_get_first_child(box)) {
        g_api.gtk_box_remove(box, child);
    }
}

void on_wifi_row_clicked(void* /*button*/, void* data) {
    auto* binding = static_cast<WifiRowBinding*>(data);
    SessionCtx* ctx = binding->ctx;
    ctx->selected_ssid = binding->ssid;
    ctx->selected_secured = binding->secured;

    std::string title = "Jaringan dipilih: " + binding->ssid;
    g_api.gtk_label_set_text(ctx->wifi_selected_lbl, title.c_str());
    g_api.gtk_editable_set_text(ctx->wifi_pwd_entry, "");
    g_api.gtk_widget_set_visible(ctx->wifi_pwd_entry, binding->secured ? 1 : 0);
    g_api.gtk_widget_set_visible(ctx->wifi_selected_box, 1);

    if (binding->secured) {
        g_api.gtk_label_set_text(
            ctx->wifi_status_lbl,
            "Masukkan password Wi-Fi (atau kosongkan jika profil sudah tersimpan).");
        g_api.gtk_widget_grab_focus(ctx->wifi_pwd_entry);
    } else {
        g_api.gtk_label_set_text(ctx->wifi_status_lbl, "Jaringan terbuka — klik Hubungkan.");
    }
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-error-text");
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-ok-text");
}

struct ScanIdlePayload {
    std::shared_ptr<AsyncGuard> guard;
    bool ok;
    std::string payload;
};

int apply_wifi_scan_on_main(void* raw) {
    std::unique_ptr<ScanIdlePayload> data(static_cast<ScanIdlePayload*>(raw));
    std::lock_guard<std::mutex> lock(data->guard->mtx);
    SessionCtx* ctx = data->guard->ctx;
    if (!ctx || ctx->window_destroyed || !ctx->wifi_list_box) {
        return 0;
    }

    g_api.gtk_widget_set_sensitive(ctx->wifi_scan_btn, 1);
    clear_box_children(ctx->wifi_list_box);
    ctx->wifi_row_bindings.clear();

    if (!data->ok) {
        void* err_lbl = g_api.gtk_label_new(data->payload.c_str());
        g_api.gtk_label_set_wrap(err_lbl, 1);
        g_api.gtk_widget_add_css_class(err_lbl, "seb-error-text");
        g_api.gtk_box_append(ctx->wifi_list_box, err_lbl);
        return 0;
    }

    std::istringstream iss(data->payload);
    std::string line;
    int count = 0;

    while (std::getline(iss, line)) {
        if (line.empty()) continue;
        // Format TSV: in_use \t ssid \t signal \t secured \t security_label
        std::vector<std::string> parts;
        std::stringstream ls(line);
        std::string item;
        while (std::getline(ls, item, '\t')) {
            parts.push_back(item);
        }
        if (parts.size() < 5) continue;

        const bool in_use = (parts[0] == "1");
        const std::string& ssid = parts[1];
        const std::string& signal = parts[2];
        const bool secured = (parts[3] == "1");
        const std::string& sec_label = parts[4];

        std::string row_text = (in_use ? "[Terhubung] " : "") + ssid + "  (" + signal + "% - " + sec_label + ")";
        const char* icon = in_use ? "network-wireless-signal-excellent-symbolic"
                                  : (secured ? "changes-prevent-symbolic" : "network-wireless-signal-ok-symbolic");

        void* btn = g_api.gtk_button_new();
        void* inner = make_icon_label_box(icon, row_text.c_str());
        g_api.gtk_button_set_child(btn, inner);

        auto binding = std::make_unique<WifiRowBinding>(WifiRowBinding{ctx, ssid, secured, in_use});
        g_api.g_signal_connect_data(
            btn,
            "clicked",
            reinterpret_cast<GCallback>(on_wifi_row_clicked),
            binding.get(),
            nullptr,
            0);
        ctx->wifi_row_bindings.push_back(std::move(binding));
        g_api.gtk_box_append(ctx->wifi_list_box, btn);
        count++;
    }

    if (count == 0) {
        void* empty_lbl = g_api.gtk_label_new("Tidak ada jaringan Wi-Fi yang terdeteksi.");
        g_api.gtk_box_append(ctx->wifi_list_box, empty_lbl);
    }

    refresh_footer_network_badge(ctx);
    return 0;
}

void trigger_async_wifi_scan(SessionCtx* ctx, bool force_rescan) {
    if (!ctx->wifi_scan_btn || !ctx->wifi_list_box) return;
    g_api.gtk_widget_set_sensitive(ctx->wifi_scan_btn, 0);
    clear_box_children(ctx->wifi_list_box);
    void* loading_lbl = g_api.gtk_label_new("Memindai jaringan Wi-Fi...");
    g_api.gtk_box_append(ctx->wifi_list_box, loading_lbl);

    auto guard = ctx->async_guard;
    SebWifiScanFn scan_fn = ctx->wifi_scan_fn;
    std::thread([guard, scan_fn, force_rescan]() {
        char buf[16384] = {0};
        bool ok = scan_fn ? scan_fn(force_rescan, buf, sizeof(buf)) : false;
        auto* payload = new ScanIdlePayload{guard, ok, std::string(buf)};
        g_api.g_idle_add(apply_wifi_scan_on_main, payload);
    }).detach();
}

void on_wifi_scan_clicked(void* /*btn*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    trigger_async_wifi_scan(ctx, true);
}

struct ConnectIdlePayload {
    std::shared_ptr<AsyncGuard> guard;
    bool ok;
    std::string message;
};

int apply_wifi_connect_on_main(void* raw) {
    std::unique_ptr<ConnectIdlePayload> data(static_cast<ConnectIdlePayload*>(raw));
    std::lock_guard<std::mutex> lock(data->guard->mtx);
    SessionCtx* ctx = data->guard->ctx;
    if (!ctx || ctx->window_destroyed) {
        return 0;
    }

    g_api.gtk_widget_set_sensitive(ctx->wifi_connect_btn, 1);
    g_api.gtk_widget_set_sensitive(ctx->wifi_scan_btn, 1);
    g_api.gtk_label_set_text(ctx->wifi_status_lbl, data->message.c_str());
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-error-text");
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-ok-text");
    g_api.gtk_widget_add_css_class(ctx->wifi_status_lbl, data->ok ? "seb-ok-text" : "seb-error-text");

    if (data->ok) {
        g_api.gtk_editable_set_text(ctx->wifi_pwd_entry, "");
    }
    refresh_footer_network_badge(ctx);
    trigger_async_wifi_scan(ctx, false);
    return 0;
}

void on_wifi_connect_clicked(void* /*btn*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->selected_ssid.empty()) {
        return;
    }
    const char* pwd_c = g_api.gtk_editable_get_text(ctx->wifi_pwd_entry);
    std::string ssid = ctx->selected_ssid;
    std::string pwd = pwd_c ? pwd_c : "";

    std::string connecting_msg = "Menghubungkan ke '" + ssid + "'...";
    g_api.gtk_label_set_text(ctx->wifi_status_lbl, connecting_msg.c_str());
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-error-text");
    g_api.gtk_widget_remove_css_class(ctx->wifi_status_lbl, "seb-ok-text");
    g_api.gtk_widget_set_sensitive(ctx->wifi_connect_btn, 0);
    g_api.gtk_widget_set_sensitive(ctx->wifi_scan_btn, 0);

    auto guard = ctx->async_guard;
    SebWifiConnectFn connect_fn = ctx->wifi_connect_fn;
    std::thread([guard, connect_fn, ssid, pwd]() {
        char msg[512] = {0};
        bool ok = connect_fn ? connect_fn(ssid.c_str(), pwd.c_str(), msg, sizeof(msg)) : false;
        auto* payload = new ConnectIdlePayload{guard, ok, std::string(msg)};
        g_api.g_idle_add(apply_wifi_connect_on_main, payload);
    }).detach();
}

void on_wifi_popover_show(void* /*popover*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    trigger_async_wifi_scan(ctx, false);
}

// --- Quit Dialog ---

int on_quit_dialog_close_req(void* /*dlg*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    ctx->quit_dialog = nullptr;
    ctx->quit_pwd_entry = nullptr;
    ctx->quit_error_label = nullptr;
    return 0;
}

void on_quit_dialog_cancel(void* /*btn*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->quit_dialog) {
        void* dlg = ctx->quit_dialog;
        ctx->quit_dialog = nullptr;
        ctx->quit_pwd_entry = nullptr;
        ctx->quit_error_label = nullptr;
        g_api.gtk_window_destroy(dlg);
    }
}

void on_quit_dialog_confirm(void* /*widget*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->require_quit_password) {
        const char* typed = ctx->quit_pwd_entry ? g_api.gtk_editable_get_text(ctx->quit_pwd_entry) : "";
        bool ok = ctx->verify_password_cb && ctx->verify_password_cb(ctx->rust_user_data, typed ? typed : "");
        if (!ok) {
            if (ctx->quit_pwd_entry) {
                g_api.gtk_editable_set_text(ctx->quit_pwd_entry, "");
                g_api.gtk_widget_grab_focus(ctx->quit_pwd_entry);
            }
            if (ctx->quit_error_label) {
                g_api.gtk_widget_set_visible(ctx->quit_error_label, 1);
            }
            return;
        }
        ctx->quit_reason = "quit_password_verified";
    } else {
        ctx->quit_reason = "user_confirmed_quit";
    }

    if (ctx->quit_dialog) {
        void* dlg = ctx->quit_dialog;
        ctx->quit_dialog = nullptr;
        ctx->quit_pwd_entry = nullptr;
        ctx->quit_error_label = nullptr;
        g_api.gtk_window_destroy(dlg);
    }
    g_quit_requested.store(true);
}

void show_quit_dialog(SessionCtx* ctx) {
    if (!ctx->allow_quit || ctx->window_destroyed) {
        return;
    }
    if (ctx->quit_dialog) {
        g_api.gtk_window_present(ctx->quit_dialog);
        return;
    }

    void* dlg = g_api.gtk_window_new();
    ctx->quit_dialog = dlg;
    g_api.gtk_window_set_title(dlg, "Konfirmasi Keluar SEB");
    g_api.gtk_window_set_transient_for(dlg, ctx->window);
    g_api.gtk_window_set_modal(dlg, 1);
    g_api.gtk_window_set_resizable(dlg, 0);
    g_api.gtk_window_set_default_size(dlg, 400, -1);

    void* vbox = g_api.gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
    set_margins(vbox, 18, 18, 20, 20);

    if (ctx->require_quit_password) {
        void* msg = g_api.gtk_label_new(
            "Sesi ujian ini dilindungi password.\nMasukkan Quit Password pengawas untuk keluar:");
        g_api.gtk_label_set_xalign(msg, 0.0f);
        g_api.gtk_label_set_wrap(msg, 1);
        g_api.gtk_box_append(vbox, msg);

        void* entry = g_api.gtk_password_entry_new();
        g_api.gtk_password_entry_set_show_peek_icon(entry, 1);
        ctx->quit_pwd_entry = entry;
        g_api.g_signal_connect_data(
            entry,
            "activate",
            reinterpret_cast<GCallback>(on_quit_dialog_confirm),
            ctx,
            nullptr,
            0);
        g_api.gtk_box_append(vbox, entry);

        void* err = g_api.gtk_label_new("Password keluar salah. Silakan coba lagi.");
        g_api.gtk_label_set_xalign(err, 0.0f);
        g_api.gtk_widget_add_css_class(err, "seb-error-text");
        g_api.gtk_widget_set_visible(err, 0);
        ctx->quit_error_label = err;
        g_api.gtk_box_append(vbox, err);
    } else {
        void* msg = g_api.gtk_label_new("Apakah Anda yakin ingin mengakhiri sesi dan keluar dari Safe Exam Browser?");
        g_api.gtk_label_set_xalign(msg, 0.0f);
        g_api.gtk_label_set_wrap(msg, 1);
        g_api.gtk_box_append(vbox, msg);
    }

    void* btn_row = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
    void* spacer = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    g_api.gtk_widget_set_hexpand(spacer, 1);
    g_api.gtk_box_append(btn_row, spacer);

    void* btn_cancel = g_api.gtk_button_new_with_label("Batal");
    void* btn_ok = g_api.gtk_button_new_with_label("Keluar Ujian");
    g_api.g_signal_connect_data(
        btn_cancel,
        "clicked",
        reinterpret_cast<GCallback>(on_quit_dialog_cancel),
        ctx,
        nullptr,
        0);
    g_api.g_signal_connect_data(
        btn_ok,
        "clicked",
        reinterpret_cast<GCallback>(on_quit_dialog_confirm),
        ctx,
        nullptr,
        0);
    g_api.gtk_box_append(btn_row, btn_cancel);
    g_api.gtk_box_append(btn_row, btn_ok);
    g_api.gtk_box_append(vbox, btn_row);

    g_api.g_signal_connect_data(
        dlg,
        "close-request",
        reinterpret_cast<GCallback>(on_quit_dialog_close_req),
        ctx,
        nullptr,
        0);

    g_api.gtk_window_set_child(dlg, vbox);
    g_api.gtk_window_present(dlg);
    if (ctx->quit_pwd_entry) {
        g_api.gtk_widget_grab_focus(ctx->quit_pwd_entry);
    }
}

void on_footer_reload_clicked(void* /*btn*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->allow_reload && ctx->webview) {
        g_api.webkit_web_view_reload(ctx->webview);
    }
}

void on_footer_quit_clicked(void* /*btn*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    show_quit_dialog(ctx);
}

// --- Window & WebKit Handlers ---

int on_close_request(void* /*window*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (!ctx->allow_quit) {
        return 1;
    }
    // Selalu alihkan Alt+F4 / klik tombol X ke dialog konfirmasi / Quit Password
    show_quit_dialog(ctx);
    return 1;
}

int on_context_menu(void* /*webview*/, void* /*menu*/, void* /*hit_test*/, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    return ctx->allow_devtools ? 0 : 1;
}

void* on_create_popup(void* /*webview*/, void* /*nav_action*/, void* /*data*/) {
    return nullptr;
}

int on_decide_policy(void* /*webview*/, void* decision, int decision_type, void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (decision_type == 0 || decision_type == 1) {
        void* action = g_api.webkit_navigation_policy_decision_get_navigation_action(decision);
        const char* uri = nullptr;
        if (action) {
            void* req = g_api.webkit_navigation_action_get_request(action);
            if (req) {
                uri = g_api.webkit_uri_request_get_uri(req);
            }
        }
        if (urls_match_quit(uri, ctx->quit_url)) {
            g_api.webkit_policy_decision_ignore(decision);
            ctx->quit_reason = "quitURL";
            g_quit_requested.store(true);
            return 1;
        }
        if (decision_type == 1) {
            // Kebijakan target="_blank": muat di jendela yang sama jika diizinkan, atau blokir penuh.
            g_api.webkit_policy_decision_ignore(decision);
            if (ctx->open_new_window_in_same && uri && std::strlen(uri) > 0 && ctx->webview) {
                g_api.webkit_web_view_load_uri(ctx->webview, uri);
            }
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
    constexpr unsigned int GDK_KEY_F5 = 0xffc2;
    constexpr unsigned int GDK_KEY_F12 = 0xffc9;

    const bool ctrl = (state & GDK_CONTROL_MASK) != 0;
    const bool shift = (state & GDK_SHIFT_MASK) != 0;

    if (!ctx->allow_devtools) {
        if (keyval == GDK_KEY_F12) return 1;
        if (ctrl && shift && (keyval == 'I' || keyval == 'i' || keyval == 'J' || keyval == 'j')) return 1;
        if (ctrl && !shift && (keyval == 'U' || keyval == 'u' || keyval == 'P' || keyval == 'p')) return 1;
    }

    // Reload: F5 atau Ctrl+R
    if (keyval == GDK_KEY_F5 || (ctrl && !shift && (keyval == 'R' || keyval == 'r'))) {
        if (ctx->allow_reload && ctx->webview) {
            g_api.webkit_web_view_reload(ctx->webview);
        }
        return 1;
    }

    // Quit: Ctrl+Q harus melewati dialog konfirmasi / Quit Password
    if (ctrl && !shift && (keyval == 'Q' || keyval == 'q')) {
        if (ctx->allow_quit) {
            show_quit_dialog(ctx);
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
        if (ctx->quit_dialog) {
            g_api.gtk_window_destroy(ctx->quit_dialog);
            ctx->quit_dialog = nullptr;
        }
        if (!ctx->window_destroyed && ctx->window) {
            g_api.gtk_window_destroy(ctx->window);
            ctx->window_destroyed = true;
        }
        g_api.g_main_loop_quit(ctx->loop);
        return 0;
    }
    return 1;
}

int on_periodic_status_timer(void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->window_destroyed) {
        return 0;
    }
    if (ctx->clock_label) {
        std::string hhmm = current_clock_hhmm();
        g_api.gtk_label_set_text(ctx->clock_label, hhmm.c_str());
    }
    refresh_footer_network_badge(ctx);
    return 1;
}

int on_auto_close_timer(void* data) {
    auto* ctx = static_cast<SessionCtx*>(data);
    if (ctx->quit_reason.empty()) {
        ctx->quit_reason = "auto_close_timer";
    }
    g_quit_requested.store(true);
    return 0;
}

void* build_wifi_popover(SessionCtx* ctx) {
    void* popover = g_api.gtk_popover_new();
    ctx->wifi_popover = popover;

    void* box = g_api.gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
    set_margins(box, 12, 12, 12, 12);
    g_api.gtk_widget_set_size_request(box, 340, -1);

    void* header_row = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    void* title = g_api.gtk_label_new("Pilih Jaringan Wi-Fi");
    g_api.gtk_label_set_xalign(title, 0.0f);
    g_api.gtk_widget_set_hexpand(title, 1);

    void* scan_btn = g_api.gtk_button_new();
    g_api.gtk_button_set_child(scan_btn, make_icon_label_box("view-refresh-symbolic", "Pindai"));
    ctx->wifi_scan_btn = scan_btn;
    g_api.g_signal_connect_data(
        scan_btn,
        "clicked",
        reinterpret_cast<GCallback>(on_wifi_scan_clicked),
        ctx,
        nullptr,
        0);

    g_api.gtk_box_append(header_row, title);
    g_api.gtk_box_append(header_row, scan_btn);
    g_api.gtk_box_append(box, header_row);

    g_api.gtk_box_append(box, g_api.gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));

    void* scrolled = g_api.gtk_scrolled_window_new();
    g_api.gtk_scrolled_window_set_min_content_height(scrolled, 190);
    void* list_box = g_api.gtk_box_new(GTK_ORIENTATION_VERTICAL, 4);
    ctx->wifi_list_box = list_box;
    g_api.gtk_scrolled_window_set_child(scrolled, list_box);
    g_api.gtk_box_append(box, scrolled);

    void* sel_box = g_api.gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
    ctx->wifi_selected_box = sel_box;
    g_api.gtk_box_append(sel_box, g_api.gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));

    void* sel_lbl = g_api.gtk_label_new("");
    g_api.gtk_label_set_xalign(sel_lbl, 0.0f);
    ctx->wifi_selected_lbl = sel_lbl;
    g_api.gtk_box_append(sel_box, sel_lbl);

    void* pwd_entry = g_api.gtk_password_entry_new();
    g_api.gtk_password_entry_set_show_peek_icon(pwd_entry, 1);
    ctx->wifi_pwd_entry = pwd_entry;
    g_api.g_signal_connect_data(
        pwd_entry,
        "activate",
        reinterpret_cast<GCallback>(on_wifi_connect_clicked),
        ctx,
        nullptr,
        0);
    g_api.gtk_box_append(sel_box, pwd_entry);

    void* connect_btn = g_api.gtk_button_new_with_label("Hubungkan Wi-Fi");
    ctx->wifi_connect_btn = connect_btn;
    g_api.g_signal_connect_data(
        connect_btn,
        "clicked",
        reinterpret_cast<GCallback>(on_wifi_connect_clicked),
        ctx,
        nullptr,
        0);
    g_api.gtk_box_append(sel_box, connect_btn);

    g_api.gtk_widget_set_visible(sel_box, 0);
    g_api.gtk_box_append(box, sel_box);

    void* status_lbl = g_api.gtk_label_new("Klik salah satu SSID di atas untuk berpindah jaringan.");
    g_api.gtk_label_set_xalign(status_lbl, 0.0f);
    g_api.gtk_label_set_wrap(status_lbl, 1);
    ctx->wifi_status_lbl = status_lbl;
    g_api.gtk_box_append(box, status_lbl);

    g_api.gtk_popover_set_child(popover, box);
    g_api.g_signal_connect_data(
        popover,
        "show",
        reinterpret_cast<GCallback>(on_wifi_popover_show),
        ctx,
        nullptr,
        0);
    return popover;
}

void* build_footer_bar(SessionCtx* ctx, const SebWebkitConfig* config) {
    void* footer = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
    g_api.gtk_widget_add_css_class(footer, "seb-footer");

    void* brand = g_api.gtk_label_new("SEB Linux");
    g_api.gtk_widget_add_css_class(brand, "seb-brand");
    g_api.gtk_box_append(footer, brand);

    if (config->allow_reload && config->show_reload_button) {
        void* reload_btn = g_api.gtk_button_new();
        g_api.gtk_button_set_child(reload_btn, make_icon_label_box("view-refresh-symbolic", "Muat Ulang"));
        g_api.g_signal_connect_data(
            reload_btn,
            "clicked",
            reinterpret_cast<GCallback>(on_footer_reload_clicked),
            ctx,
            nullptr,
            0);
        g_api.gtk_box_append(footer, reload_btn);
    }

    void* spacer = g_api.gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    g_api.gtk_widget_set_hexpand(spacer, 1);
    g_api.gtk_box_append(footer, spacer);

    if (config->allow_wlan) {
        void* wifi_menu_btn = g_api.gtk_menu_button_new();
        void* wifi_inner = make_icon_label_box(
            "network-wireless-signal-excellent-symbolic",
            "Jaringan",
            &ctx->wifi_footer_img,
            &ctx->wifi_footer_lbl);
        g_api.gtk_menu_button_set_child(wifi_menu_btn, wifi_inner);
        g_api.gtk_menu_button_set_popover(wifi_menu_btn, build_wifi_popover(ctx));
        refresh_footer_network_badge(ctx);
        g_api.gtk_box_append(footer, wifi_menu_btn);
    }

    if (config->show_time) {
        std::string hhmm = current_clock_hhmm();
        void* clk = g_api.gtk_label_new(hhmm.c_str());
        g_api.gtk_widget_add_css_class(clk, "seb-clock");
        ctx->clock_label = clk;
        g_api.gtk_box_append(footer, clk);
    }

    if (config->allow_quit) {
        void* quit_btn = g_api.gtk_button_new();
        g_api.gtk_widget_add_css_class(quit_btn, "seb-quit-btn");
        g_api.gtk_button_set_child(quit_btn, make_icon_label_box("application-exit-symbolic", "Keluar"));
        g_api.g_signal_connect_data(
            quit_btn,
            "clicked",
            reinterpret_cast<GCallback>(on_footer_quit_clicked),
            ctx,
            nullptr,
            0);
        g_api.gtk_box_append(footer, quit_btn);
    }

    return footer;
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
    SebVerifyPasswordCallback verify_password,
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

    if (void* display = g_api.gdk_display_get_default()) {
        void* css = g_api.gtk_css_provider_new();
        g_api.gtk_css_provider_load_from_string(css, SEB_FOOTER_CSS);
        g_api.gtk_style_context_add_provider_for_display(
            display,
            css,
            GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
        g_api.g_object_unref(css);
    }

    SessionCtx ctx;
    ctx.loop = g_api.g_main_loop_new(nullptr, 0);
    ctx.quit_url = config->quit_url ? config->quit_url : "";
    ctx.allow_quit = config->allow_quit;
    ctx.require_quit_password = config->require_quit_password;
    ctx.allow_devtools = config->allow_devtools;
    ctx.allow_reload = config->allow_reload;
    ctx.open_new_window_in_same = config->open_new_window_in_same;
    ctx.verify_password_cb = verify_password;
    ctx.rust_user_data = user_data;
    ctx.wifi_summary_fn = config->wifi_summary_fn;
    ctx.wifi_scan_fn = config->wifi_scan_fn;
    ctx.wifi_connect_fn = config->wifi_connect_fn;
    ctx.async_guard = std::make_shared<AsyncGuard>();
    ctx.async_guard->ctx = &ctx;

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
        g_api.gtk_window_set_default_size(window, 1280, 820);
    }

    unsigned long wk_type = g_api.webkit_web_view_get_type();
    void* webview = g_api.g_object_new(
        wk_type,
        "network-session",
        session,
        static_cast<const char*>(nullptr));
    ctx.webview = webview;

    g_api.gtk_widget_set_hexpand(webview, 1);
    g_api.gtk_widget_set_vexpand(webview, 1);

    void* settings = g_api.webkit_web_view_get_settings(webview);
    if (settings) {
        g_api.webkit_settings_set_enable_developer_extras(settings, config->allow_devtools ? 1 : 0);
        g_api.webkit_settings_set_enable_back_forward_navigation_gestures(settings, 0);
        g_api.webkit_settings_set_user_agent_with_application_details(settings, "SEB", "0.4.0");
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
    g_api.gtk_event_controller_set_propagation_phase(key_ctrl, 1);
    g_api.g_signal_connect_data(
        key_ctrl,
        "key-pressed",
        reinterpret_cast<GCallback>(on_key_pressed),
        &ctx,
        nullptr,
        0);
    g_api.gtk_widget_add_controller(window, key_ctrl);

    void* root_vbox = g_api.gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
    g_api.gtk_box_append(root_vbox, webview);
    if (config->show_taskbar) {
        g_api.gtk_box_append(root_vbox, build_footer_bar(&ctx, config));
    }

    g_api.gtk_window_set_child(window, root_vbox);
    g_api.webkit_web_view_load_uri(webview, config->start_url);
    g_api.gtk_window_present(window);

    g_api.g_timeout_add(50, on_poll_quit_timer, &ctx);
    if (config->show_taskbar && (config->show_time || config->allow_wlan)) {
        g_api.g_timeout_add(5000, on_periodic_status_timer, &ctx);
    }
    if (config->auto_close_ms > 0) {
        g_api.g_timeout_add(config->auto_close_ms, on_auto_close_timer, &ctx);
    }

    g_api.g_main_loop_run(ctx.loop);

    {
        std::lock_guard<std::mutex> lock(ctx.async_guard->mtx);
        ctx.async_guard->ctx = nullptr;
    }

    if (ctx.quit_dialog) {
        g_api.gtk_window_destroy(ctx.quit_dialog);
        ctx.quit_dialog = nullptr;
    }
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
