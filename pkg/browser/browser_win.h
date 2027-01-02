// What browser_win.c (the pages in the window) and heard_win.c (what the browser tells of them) share. Names that both see begin with workspace_view_, for they stand beside all names of Blood in one program.
#pragma once
#define UNICODE
#define COBJMACROS
#define CINTERFACE
#include <windows.h>
#include <commctrl.h>
#include <imm.h>
#include <shlwapi.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>
#include "microsoft/WebView2.h"

// What came, as browser.blood reads it.
enum { SAID = 1, READY, FAILED, TOOK, LEFT, KEY, ASKED, GOES, RUNS, LED };

// Messages to our own window, far above those of Blood (WM_APP + 1, shell_win.c:10 of v0.0.28).
enum { KEYS_TO_PAGE = WM_APP + 201, WARMED = WM_APP + 202, FAILS = WM_APP + 203 };

typedef struct View View;
// One handler of COM. All handlers of a view are counted together with it, so it stays in memory until the browser has let go of the last one: an answer may come after the view was closed.
typedef struct { const void *table; View *view; } Ear;
typedef struct { void *ask, *add, *let, *call; const IID *is; } Table;
enum { TOLD, PRESSED, GOT, TABBED, BROKE, WANTS, STARTS, WINDOW, MAY, LOADS, LISTED, MADE, EARS };

// A file that the page waits for.
typedef struct Wait { struct Wait *next; uint32_t n; ICoreWebView2WebResourceRequestedEventArgs *args; ICoreWebView2Deferral *until; } Wait;

struct View {
    View *next;
    LONG counted;
    uint32_t n;
    BOOL closed, failed, covered, hidden;
    size_t unread;                  // what its messages in the queue take
    wchar_t *origin;                // `http://retro.localhost`
    HWND host;
    ICoreWebView2Environment *env;  // the browser that it was made by. Kept as long as the view: a late question still gets its no
    ICoreWebView2Controller *controller;
    ICoreWebView2 *page;
    RECT at, laid;                  // its place, and where it stands on the screen: another one while the edge of the window is pulled
    RECT part; int32_t round;       // what is cut out of it
    ULONGLONG pressed; uint64_t press;  // when Windows last told of a press inside, and which of all presses that was
    Wait *waits;
    Ear ears[EARS];
};

typedef enum { NOBODY, ASKING, THERE } Browser;

extern struct Workspace_views {
    HWND window;
    wchar_t *store, *loader;
    const uint32_t *ours; uint64_t many_ours;
    Browser browser;
    ICoreWebView2Environment *env;
    ULONGLONG ahead; BOOL warming;  // when a thread went ahead to the browser part, and whether it is still on its way
    View *views;
    uint32_t keys;                  // the view that shall have the keys, 0: our window
    uint32_t led, leads[4]; uint64_t many_leads;    // the keys of our window that lead into this view now
    uint64_t presses, press;        // all presses, and the last one that gave our window the keys
    BOOL down;                      // it is still held
    uint32_t last_wait;
    BOOL hidden, away;              // our window was hidden; it is hidden or small
    BOOL pulled; SIZE size;         // the edge of the window is pulled, and the size from before
} workspace_views;
#define g workspace_views
static inline View *view_of(uint32_t n) { View *v = g.views; while (v && v->n != n) v = v->next; return v; }

// browser_win.c
void workspace_view_close(uint32_t n);
// heard_win.c
extern const Table *const workspace_view_ears[MADE];
ULONG STDMETHODCALLTYPE workspace_view_add(Ear *me);
ULONG STDMETHODCALLTYPE workspace_view_let(Ear *me);
HRESULT STDMETHODCALLTYPE workspace_view_ask(Ear *me, REFIID id, void **out);
#define TABLE(NAME, IS) static const Table NAME##_table = { (void *)workspace_view_ask, (void *)workspace_view_add, (void *)workspace_view_let, (void *)NAME, &IID_ICoreWebView2##IS##Handler }
void *workspace_view_fetch(size_t size);
void workspace_view_put(uint32_t kind, const View *v, int64_t number);
void workspace_view_fail(View *v, int64_t why);
void workspace_view_no(uint32_t n, int64_t why);
void workspace_view_empty(void);
void workspace_view_to_window(void);
void workspace_view_reply(View *v, ICoreWebView2WebResourceRequestedEventArgs *args, int status, const wchar_t *heads, const uint8_t *body, uint64_t size);
uint32_t workspace_view_of_page(const wchar_t *origin, const wchar_t *address);   // both here for their tests, browser_tests.blood
uint32_t workspace_view_key(uint32_t code);
uint32_t workspace_view_held(uint32_t code);
