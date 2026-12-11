#include "cef_shim.h"

#include <atomic>
#include <chrono>
#include <cstring>
#include <string>
#include <thread>

static std::atomic<bool> g_quit_requested{false};

#ifdef SEB_WITH_CEF
#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_client.h"
#include "include/cef_context_menu_handler.h"
#include "include/cef_keyboard_handler.h"
#include "include/cef_life_span_handler.h"
#include "include/cef_request_handler.h"
#include "include/wrapper/cef_helpers.h"

namespace {

class SebBrowserClient : public CefClient,
                         public CefLifeSpanHandler,
                         public CefContextMenuHandler,
                         public CefKeyboardHandler,
                         public CefRequestHandler {
public:
    SebBrowserClient(std::string quit_url, bool allow_devtools, SebQuitCallback cb, void* user_data)
        : quit_url_(std::move(quit_url)),
          allow_devtools_(allow_devtools),
          on_quit_(cb),
          user_data_(user_data) {}

    CefRefPtr<CefLifeSpanHandler> GetLifeSpanHandler() override { return this; }
    CefRefPtr<CefContextMenuHandler> GetContextMenuHandler() override { return this; }
    CefRefPtr<CefKeyboardHandler> GetKeyboardHandler() override { return this; }
    CefRefPtr<CefRequestHandler> GetRequestHandler() override { return this; }

    bool OnBeforePopup(CefRefPtr<CefBrowser> browser,
                       CefRefPtr<CefFrame> frame,
                       const CefString& target_url,
                       const CefString& target_frame_name,
                       CefLifeSpanHandler::WindowOpenDisposition target_disposition,
                       bool user_gesture,
                       const CefPopupFeatures& popupFeatures,
                       CefWindowInfo& windowInfo,
                       CefRefPtr<CefClient>& client,
                       CefBrowserSettings& settings,
                       CefRefPtr<CefDictionaryValue>& extra_info,
                       bool* no_javascript_access) override {
        // Blokir popup eksternal; navigasi tetap di browser utama jika diizinkan.
        return true;
    }

    void OnBeforeClose(CefRefPtr<CefBrowser> browser) override {
        CefQuitMessageLoop();
    }

    void OnBeforeContextMenu(CefRefPtr<CefBrowser> browser,
                             CefRefPtr<CefFrame> frame,
                             CefRefPtr<CefContextMenuParams> params,
                             CefRefPtr<CefMenuModel> model) override {
        if (!allow_devtools_) {
            model->Clear();
        }
    }

    bool OnPreKeyEvent(CefRefPtr<CefBrowser> browser,
                       const CefKeyEvent& event,
                       CefEventHandle os_event,
                       bool* is_keyboard_shortcut) override {
        // Blokir F12 / Ctrl+Shift+I jika allow_devtools_ == false
        if (!allow_devtools_ && event.windows_key_code == 0x7B) {
            return true;
        }
        return false;
    }

    bool OnBeforeBrowse(CefRefPtr<CefBrowser> browser,
                        CefRefPtr<CefFrame> frame,
                        CefRefPtr<CefRequest> request,
                        bool user_gesture,
                        bool is_redirect) override {
        if (!quit_url_.empty() && request->GetURL().ToString() == quit_url_) {
            if (on_quit_) {
                on_quit_(user_data_, "quitURL");
            }
            CefQuitMessageLoop();
            return true;
        }
        return false;
    }

private:
    std::string quit_url_;
    bool allow_devtools_;
    SebQuitCallback on_quit_;
    void* user_data_;

    IMPLEMENT_REFCOUNTING(SebBrowserClient);
};

} // namespace

int seb_cef_run(const SebCefConfig* config, SebQuitCallback on_quit, void* user_data) {
    if (!config || !config->start_url) {
        return 1;
    }
    g_quit_requested.store(false);

    CefMainArgs main_args(0, nullptr);
    int exit_code = CefExecuteProcess(main_args, nullptr, nullptr);
    if (exit_code >= 0) {
        return exit_code;
    }

    CefSettings settings;
    settings.no_sandbox = false;
    if (config->cache_path && std::strlen(config->cache_path) > 0) {
        CefString(&settings.cache_path).FromASCII(config->cache_path);
    }

    if (!CefInitialize(main_args, settings, nullptr, nullptr)) {
        return 2;
    }

    CefWindowInfo window_info;
    CefBrowserSettings browser_settings;
    std::string quit_url = config->quit_url ? config->quit_url : "";
    CefRefPtr<SebBrowserClient> client(
        new SebBrowserClient(quit_url, config->allow_devtools, on_quit, user_data));

    CefBrowserHost::CreateBrowser(window_info, client, config->start_url, browser_settings, nullptr, nullptr);
    CefRunMessageLoop();
    CefShutdown();
    return 0;
}

void seb_cef_request_quit(void) {
    g_quit_requested.store(true);
    CefQuitMessageLoop();
}

bool seb_cef_is_native_enabled(void) {
    return true;
}

#else

int seb_cef_run(const SebCefConfig* config, SebQuitCallback on_quit, void* user_data) {
    if (!config || !config->start_url || std::strlen(config->start_url) == 0) {
        return 1;
    }
    g_quit_requested.store(false);

    if (config->headless_smoke_exit) {
        if (on_quit) {
            on_quit(user_data, "headless_smoke_exit");
        }
        return 0;
    }

    while (!g_quit_requested.load()) {
        std::this_thread::sleep_for(std::chrono::milliseconds(50));
    }

    if (on_quit) {
        on_quit(user_data, "signal_or_request");
    }
    return 0;
}

void seb_cef_request_quit(void) {
    g_quit_requested.store(true);
}

bool seb_cef_is_native_enabled(void) {
    return false;
}

#endif
