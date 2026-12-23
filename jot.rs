// Jot (Rust), прототип: RichEdit + скрытие разметки, Per-Monitor DPI v2, атомарное сохранение, светлая/тёмная тема.
// Сборка: cargo build --release. Запуск: cargo run -- файл.md. Ctrl+S сохранить, Ctrl+Q выйти, Ctrl+T тема.
// Стили кладутся через TOM (ITextRange::SetFont с заготовками-дубликатами ITextFont), а НЕ через EM_SETCHARFORMAT: тот красит только
// выделение, и каждое программное выделение двигало прокрутку и рвало мышиное выделение. TOM диапазон выделения и прокрутки не трогает.
// Ноль крейтов: WinAPI/COM объявлены руками. Константы и порядок методов vtable сверены с richedit.h/winuser.h/tom.h (mingw-w64),
// windows-docs-rs и документацией Microsoft; WS_OVERLAPPEDWINDOW=0x00CF0000 и MB_ICONERROR=MB_ICONHAND=0x10 - по сумме/псевдониму значений.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicI32, AtomicI64, AtomicIsize, AtomicUsize, Ordering::Relaxed};
use std::{collections::{HashMap, HashSet}, path::Path, ffi::c_void, mem::size_of, mem::transmute, mem::zeroed, path::PathBuf, ptr::null, ptr::null_mut, sync::LazyLock, sync::Mutex, sync::OnceLock};

#[repr(C)] struct Msg { hwnd: isize, message: u32, wparam: usize, lparam: isize, time: u32, pt: [i32; 2], l_private: u32 }
type WndProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;
#[repr(C)] struct WndClassExW { cb_size: u32, style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, inst: isize, icon: isize, cursor: isize, bg: isize, menu: *const u16, class: *const u16, icon_sm: isize }
#[repr(C)] struct NmHdr { hwnd_from: isize, id_from: usize, code: u32 }
// GETTEXTEX; GETTEXTLENGTHEX и SETTEXTEX имеют ту же раскладку первых двух полей (flags, codepage).
#[repr(C)] struct TextEx { cb: u32, flags: u32, codepage: u32, def_char: *const u8, used_def: *mut i32 }

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, inst: isize, param: *mut c_void) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn DestroyWindow(hwnd: isize) -> i32;
    fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
    fn LoadCursorW(inst: isize, name: usize) -> isize;
    fn SendMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    fn SendMessageTimeoutW(hwnd: isize, msg: u32, wp: usize, lp: isize, flags: u32, ms: u32, res: *mut usize) -> isize; fn FindWindowExW(parent: isize, after: isize, class: *const u16, title: *const u16) -> isize; fn IsIconic(h: isize) -> i32;
    fn MoveWindow(hwnd: isize, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn SetWindowTextW(hwnd: isize, text: *const u16) -> i32;
    fn SetFocus(hwnd: isize) -> isize; fn GetFocus() -> isize; fn ValidateRect(hwnd: isize, rc: *const [i32; 4]) -> i32;
    fn GetKeyState(vk: i32) -> i16;
    fn SetTimer(hwnd: isize, id: usize, ms: u32, f: usize) -> usize;
    fn KillTimer(hwnd: isize, id: usize) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, ini: u32) -> i32;
    fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, kind: u32) -> i32;
    fn SetWindowLongPtrW(hwnd: isize, idx: i32, val: isize) -> isize;
    fn CallWindowProcW(prev: isize, hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
    fn GetClientRect(hwnd: isize, rc: *mut [i32; 4]) -> i32;
    fn FillRect(dc: isize, rc: *const [i32; 4], brush: isize) -> i32;
    fn GetDpiForWindow(hwnd: isize) -> u32; fn InvalidateRect(hwnd: isize, rc: *const [i32; 4], erase: i32) -> i32;
    fn OpenClipboard(hwnd: isize) -> i32; fn EmptyClipboard() -> i32; fn CloseClipboard() -> i32; fn GetClipboardData(fmt: u32) -> isize; fn RegisterClipboardFormatW(name: *const u16) -> u32; fn SetClipboardData(fmt: u32, h: isize) -> isize;
    fn IsClipboardFormatAvailable(f: u32) -> i32;
    fn GetUpdateRect(h: isize, rc: *mut [i32; 4], erase: i32) -> i32;
    fn BeginPaint(h: isize, ps: *mut [isize; 9]) -> isize; fn EndPaint(h: isize, ps: *const [isize; 9]) -> i32; // PAINTSTRUCT x64 = 72 байта, hdc первым полем
    fn SetCapture(h: isize) -> isize; fn ReleaseCapture() -> i32; fn SetCursor(c: isize) -> isize; fn GetWindowTextW(h: isize, buf: *mut u16, n: i32) -> i32;
    fn TrackMouseEvent(t: *mut [usize; 3]) -> i32; // TRACKMOUSEEVENT x64 = 24 байта: cbSize/dwFlags, hwndTrack, dwHoverTime
    fn CreatePopupMenu() -> isize; fn AppendMenuW(m: isize, f: u32, id: usize, s: *const u16) -> i32; fn TrackPopupMenu(m: isize, f: u32, x: i32, y: i32, r: i32, h: isize, rc: *const [i32; 4]) -> i32; fn DestroyMenu(m: isize) -> i32;
    fn IsWindow(h: isize) -> i32; fn HideCaret(h: isize) -> i32; fn ShowCaret(h: isize) -> i32; fn GetWindowRect(h: isize, r: *mut [i32; 4]) -> i32; fn MonitorFromPoint(pt: i64, flags: u32) -> isize; fn GetMonitorInfoW(h: isize, mi: *mut [i32; 10]) -> i32; fn SetForegroundWindow(h: isize) -> i32; fn GetUpdateRgn(h: isize, rgn: isize, erase: i32) -> i32; fn UpdateLayeredWindow(h: isize, hdst: isize, pdst: *const [i32; 2], psz: *const [i32; 2], hsrc: isize, psrc: *const [i32; 2], key: u32, blend: *const u32, flags: u32) -> i32; fn ScreenToClient(h: isize, p: *mut [i32; 2]) -> i32; fn GetCursorPos(p: *mut [i32; 2]) -> i32;
    fn SetProcessDpiAwarenessContext(ctx: isize) -> i32; // Win10 1703+, на старых вернёт 0: останемся без DPI-awareness
    fn CreateIconIndirect(ii: *const [isize; 4]) -> isize;
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    fn SHGetFileInfoW(path: *const u16, attr: u32, sfi: *mut ShFileInfo, cb: u32, flags: u32) -> isize;
    fn SHFileOperationW(op: *mut ShFileOp) -> i32;
    fn DragAcceptFiles(h: isize, on: i32); fn DragQueryFileW(hd: isize, i: u32, buf: *mut u16, cch: u32) -> u32; fn DragQueryPoint(hd: isize, p: *mut [i32; 2]) -> i32; fn DragFinish(hd: isize);
    fn SHBrowseForFolderW(bi: *const [usize; 8]) -> isize; fn SHGetPathFromIDListW(pidl: isize, path: *mut u16) -> i32;
}
#[link(name = "comctl32")]
unsafe extern "system" { fn InitCommonControlsEx(icc: *const [u32; 2]) -> i32; }
#[link(name = "uxtheme")]
unsafe extern "system" { fn SetWindowTheme(h: isize, app: *const u16, ids: *const u16) -> i32; }
// Раскладки x64 (mingw-w64 commctrl.h/shellapi.h, смещения посчитаны по порядку полей): SHFILEINFOW 696 байт, SHFILEOPSTRUCTW 56 байт (на x64 без упаковки).
#[repr(C)] struct ShFileInfo { icon: isize, idx: i32, attr: u32, name: [u16; 260], kind: [u16; 80] }
#[repr(C)] struct ShFileOp { hwnd: isize, func: u32, from: *const u16, to: *const u16, flags: u16, aborted: i32, map: isize, title: *const u16 }
// TVINSERTSTRUCTW с TVITEMEXW (80 байт) после hParent/hInsertAfter; поля TVITEMW по порядку.
#[repr(C)] struct TvIns { parent: isize, after: isize, mask: u32, h_item: isize, state: u32, smask: u32, text: *const u16, cch: i32, img: i32, simg: i32, kids: i32, param: isize, pad: [u8; 24] }
// NMTREEVIEWW: заголовок, action, два TVITEMW по 56 байт ([isize; 7]: [1] = hItem, [6] = lParam), точка.
#[repr(C)] struct NmTv { hdr: NmHdr, action: u32, _p: u32, old: [isize; 7], new: [isize; 7], pt: [i32; 2] }
#[repr(C)] struct TipInfo { cb: u32, flags: u32, hwnd: isize, id: usize, rc: [i32; 4], inst: isize, text: *const u16, param: isize, res: isize }
#[link(name = "msimg32")]
unsafe extern "system" { fn AlphaBlend(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, sw: i32, sh: i32, bf: u32) -> i32; }
#[link(name = "gdi32")]
unsafe extern "system" {
    fn SetViewportOrgEx(dc: isize, x: i32, y: i32, old: *mut [i32; 2]) -> i32; fn OffsetRgn(rgn: isize, dx: i32, dy: i32) -> i32; fn CreateRectRgn(l: i32, t: i32, r: i32, b: i32) -> isize; fn SelectClipRgn(dc: isize, rgn: isize) -> i32; fn CreateDIBSection(dc: isize, bi: *const i32, usage: u32, bits: *mut *mut u32, sec: isize, off: u32) -> isize;
    fn CreateSolidBrush(c: u32) -> isize; fn DeleteObject(o: isize) -> i32; fn SelectObject(dc: isize, o: isize) -> isize; fn CreatePen(style: i32, w: i32, c: u32) -> isize; fn GetStockObject(i: i32) -> isize; fn Ellipse(dc: isize, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, outp: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> isize;
    fn GetTextExtentPoint32W(dc: isize, s: *const u16, n: i32, sz: *mut [i32; 2]) -> i32;
    fn TextOutW(dc: isize, x: i32, y: i32, s: *const u16, n: i32) -> i32;
    fn SetBkColor(dc: isize, c: u32) -> u32; fn SetTextColor(dc: isize, c: u32) -> u32; fn SetBkMode(dc: isize, mode: i32) -> i32;
    fn CreateCompatibleDC(dc: isize) -> isize; fn CreateCompatibleBitmap(dc: isize, w: i32, h: i32) -> isize; fn DeleteDC(dc: isize) -> i32;
    fn BitBlt(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, rop: u32) -> i32;
    fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> isize;
}
#[link(name = "kernel32")]
unsafe extern "system" { fn K32EmptyWorkingSet(p: isize) -> i32; fn GetCurrentProcess() -> isize; fn GetModuleHandleW(name: *const u16) -> isize; fn LoadLibraryW(name: *const u16) -> isize; fn GetLocalTime(t: *mut [u16; 8]);
    fn CreateActCtxW(c: *const [usize; 7]) -> isize; fn ActivateActCtx(h: isize, cookie: *mut usize) -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize; fn GlobalLock(h: isize) -> *mut c_void; fn GlobalUnlock(h: isize) -> i32; fn GlobalSize(h: isize) -> usize; }
#[link(name = "ole32")]
unsafe extern "system" { fn CoInitializeEx(r: isize, f: u32) -> i32; fn RevokeDragDrop(h: isize) -> i32; fn CoCreateInstance(clsid: *const u8, outer: isize, ctx: u32, iid: *const u8, out: *mut isize) -> i32; }
#[link(name = "oleaut32")]
unsafe extern "system" { fn SysAllocString(s: *const u16) -> *mut u16; fn SysFreeString(s: *mut u16); }
// Выбор GDI-объекта в DC с автоматическим возвратом прежнего при выходе из области: шрифт, выбранный в DC, удалить нельзя (утечка на каждую перерисовку).
struct SelectObj { dc: isize, old: isize }
impl SelectObj { fn new(dc: isize, obj: isize) -> Self { Self { dc, old: unsafe { SelectObject(dc, obj) } } } }
impl Drop for SelectObj { fn drop(&mut self) { if self.dc != 0 && self.old != 0 { unsafe { SelectObject(self.dc, self.old); } } } }

const WM_CREATE: u32 = 1; const WM_DESTROY: u32 = 2; const WM_SIZE: u32 = 5; const WM_SETFOCUS: u32 = 7;
const WM_CLOSE: u32 = 0x10; const WM_NOTIFY: u32 = 0x4E; const WM_KEYDOWN: u32 = 0x100; const WM_COMMAND: u32 = 0x111;
const WM_TIMER: u32 = 0x113; const WM_MOUSEWHEEL: u32 = 0x20A; const WM_DPICHANGED: u32 = 0x2E0;
const TV_PAD: f32 = 3.5; // TV_PAD - поля текста в строке таблицы сверху/снизу, пт
const WM_CUT: u32 = 0x300; const WM_COPY: u32 = 0x301; const WM_PASTE: u32 = 0x302; const EM_REPLACESEL: u32 = 0xC2; const WM_PAINT: u32 = 0xF; const WM_LBUTTONDOWN: u32 = 0x201; const EM_CHARFROMPOS: u32 = 0xD7; const EM_LINEINDEX: u32 = 0xBB; const EM_SETMARGINS: u32 = 0xD3; const EM_GETFIRSTVISIBLELINE: u32 = 0xCE; const EM_POSFROMCHAR: u32 = 0xD6;
const EM_GETMODIFY: u32 = 0xB8; const EM_SETMODIFY: u32 = 0xB9; const EM_LINEFROMCHAR: u32 = 0xC9;
const EM_EXLIMITTEXT: u32 = 0x400 + 53; const EM_GETSCROLLPOS: u32 = 0x400 + 221; const EM_SETSCROLLPOS: u32 = 0x400 + 222; const EM_EXGETSEL: u32 = 0x400 + 52; const EM_EXSETSEL: u32 = 0x400 + 55; const EM_GETOLEINTERFACE: u32 = 0x400 + 60; const EM_SETBKGNDCOLOR: u32 = 0x400 + 67; const EM_SETEVENTMASK: u32 = 0x400 + 69;
const EM_GETTEXTEX: u32 = 0x400 + 94; const EM_GETTEXTLENGTHEX: u32 = 0x400 + 95; const EM_SETTEXTEX: u32 = 0x400 + 97;
const EN_CHANGE: u32 = 0x300; const EN_SELCHANGE: u32 = 0x702; const ENM_EVENTS: isize = 1 | 0x80000; // ENM_CHANGE | ENM_SELCHANGE
const GT_RAWTEXT: u32 = 4; const GTL_NUMCHARS: u32 = 8; const CP_UTF16: u32 = 1200;
// tom.h: tomTrue=-1, tomFalse=0, tomUndefined=-9999999 (для дубликата шрифта: "не менять"), tomSuspend/tomResume - пауза отмены с сохранением буфера.
const TRUE: isize = -1; const U: isize = -9999999; const TOM_SUSPEND: isize = -9999995; const TOM_RESUME: isize = -9999994;
// IID_ITextDocument {8CC497C0-A1DF-11CE-8098-00AA0047BE5D} в порядке байт GUID (little-endian для первых трёх полей).
const IID_ITEXTDOCUMENT: [u8; 16] = [0xC0, 0x97, 0xC4, 0x8C, 0xDF, 0xA1, 0xCE, 0x11, 0x80, 0x98, 0x00, 0xAA, 0x00, 0x47, 0xBE, 0x5D];
const WS_CHILD_RICH: u32 = 0x4000_0000 | 0x1000_0000 | 0x20_0000 | 4 | 0x40 | 0x100 | 0x1000; // CHILD|VISIBLE|VSCROLL|MULTILINE|AUTOVSCROLL|NOHIDESEL|WANTRETURN
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const HEADING_SCALE: [f32; 6] = [1.8, 1.5, 1.3, 1.15, 1.05, 1.0];
const UI: &str = "Segoe UI";
const CODE: &str = "Consolas";
// Цвета COLORREF (0x00BBGGRR): [фон окна, текст, фон кода, текст кода, приглушённый (язык у блока кода), ссылка]. Контраст текста на своём фоне не ниже ~5:1.
const THEMES: [[u32; 6]; 2] = [[0xFFFFFF, 0x202020, 0xF1EEEC, 0x2C39B3, 0x6A6057, 0xC06000], [0x1E1E1E, 0xD4D4D4, 0x393633, 0x6FA1E3, 0xAEA59D, 0xFEA86E]];
// Callout "> [!тип] заголовок": виды (слова типа через пробел, цвет COLORREF); не найденный тип - приглушённый (индекс 4). Цвета средней яркости: читаются на обеих темах.
const KINDS: [(&str, u32); 4] = [("note info", 0xDC823C), ("tip success check done", 0x5AA032), ("warning caution attention", 0x1E96E6), ("danger error failure bug", 0x3C3CD2)];
// Индексы заготовок стилей: база (полный сброс), заголовки h1..h6, жирный, курсив, код, подпись языка, скрыть, жирный курсив.
const T_BASE: usize = 0; const T_H: usize = 1; const T_BOLD: usize = 7; const T_ITALIC: usize = 8; const T_CODE: usize = 9; const T_INFO: usize = 10; const T_HIDE: usize = 11; const T_BI: usize = 12; const T_QUOTE: usize = 13; const T_DONE: usize = 14; const T_LINK: usize = 15; const T_STRIKE: usize = 16; const T_UNDER: usize = 17; const T_TINY: usize = 18; const T_ROW: usize = 19; const T_SEP: usize = 20; const T_CO: usize = 21; // T_CO..T_CO+4: жирный цветом вида callout
const T_MATH: usize = 26; const T_SUB: usize = 27; const T_SUP: usize = 28; const T_MARK: usize = 29; const T_CB: usize = 30; const T_CBMARK: usize = 31; // T_MATH: формула \(..\) (шрифт), T_SUB/T_SUP: индексы, T_MARK: ==выделение==, T_CB: блок кода, T_CBMARK: "[ ]"/"[x]" цветом фона - текст не мелькает до отрисовки квадрата
const WM_CONTEXTMENU: u32 = 0x7B; const EM_CANUNDO: u32 = 0xC6; const WM_UNDO: u32 = 0x304;

// Состояние в атомиках: оконной процедуре контекст передать нечем, порт на WinAPI прямой.
static RICH: AtomicIsize = AtomicIsize::new(0);
static MAIN: AtomicIsize = AtomicIsize::new(0);
static DOC: AtomicIsize = AtomicIsize::new(0); // ITextDocument*, живёт столько же, сколько окно
static RNG: AtomicIsize = AtomicIsize::new(0); // ITextRange* на время одной перестилизации
static TPL: [AtomicIsize; 32] = [const { AtomicIsize::new(0) }; 32]; // ITextFont-дубликаты
static IN_RESTYLE: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(true);
static SCR: AtomicI32 = AtomicI32::new(0); // прокрутка (px) при последней отрисовке оверлея: разница сдвигает прямоугольник своей каретки
static BLINK: AtomicBool = AtomicBool::new(true); // фаза мигания своей каретки в ячейке таблицы
static CARET: Mutex<[i32; 4]> = Mutex::new([0; 4]); // её прямоугольник (нули - не рисуется), обновляет decorate
static DARK: AtomicBool = AtomicBool::new(true);
// Строки выделения при последней стилизации: пока они те же и текст не менялся, проход не нужен.
static LAST_LINES: AtomicI64 = AtomicI64::new(-1);
// Снимок после последней стилизации: текст, выделение, "сирота" ```. По нему находим изменённый фрагмент (общий префикс/суффикс).
static PREV: Mutex<(Vec<u16>, usize, usize, Fx)> = Mutex::new((Vec::new(), 0, 0, Vec::new()));
// Диапазоны блоков кода [начало, конец]: внутри них разметка (> и - [ ]) не оформляется и не рисуется. Обновляется в restyle.
static FENCES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
static OLD_RICH: AtomicIsize = AtomicIsize::new(0); // исходная оконная процедура RichEdit (подкласс для рисования полосы цитаты и чекбоксов)
static CUR: Mutex<Option<PathBuf>> = Mutex::new(None); // открытая заметка (None - ничего не открыто)
static ROOT: OnceLock<PathBuf> = OnceLock::new(); // корень дерева заметок
static READ: AtomicBool = AtomicBool::new(false); // показать технические символы: разметка видна на всех строках
static PIN: AtomicBool = AtomicBool::new(false); // окно поверх остальных
static BASE: AtomicU32 = AtomicU32::new(0x4130_0000); // размер шрифта в пт как f32 (11.0): A+ / A-
const LIST_GAP: f32 = 8.0; // интервал после пункта списка, пт
const BUILD: &str = "23.12.2026-18";
fn base_pt() -> f32 { f32::from_bits(BASE.load(Relaxed)) }

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn th(i: usize) -> u32 { THEMES[DARK.load(Relaxed) as usize][i] }
fn co_color(k: usize) -> u32 { KINDS.get(k).map_or(th(4), |c| c.1) }
fn error_box(t: &str) { unsafe { MessageBoxW(0, w(t).as_ptr(), w("Jot").as_ptr(), 0x10); } }
fn send(msg: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(RICH.load(Relaxed), msg, wp, lp) } }
fn xy(lp: isize) -> [i32; 2] { [(lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32] } // клиентские координаты мыши из lParam (со знаком)
fn set_title(extra: &str) {
    let n = CUR.lock().unwrap().as_ref().and_then(|p| p.file_stem().map(|s| format!(" · {}", s.to_string_lossy()))).unwrap_or_default();
    unsafe { SetWindowTextW(MAIN.load(Relaxed), w(&format!("Jot · сборка {BUILD}{n}{}", if extra.is_empty() { String::new() } else { format!(" [{extra}]") })).as_ptr()); }
}

// COM без крейтов: метод №n из vtable. Целочисленные аргументы везде isize: на x64 они идут в тех же регистрах, что и long/указатели,
// а long читается младшими 32 битами (знак сохраняется). Только float (xmm1) отдельным типом.
type C0 = unsafe extern "system" fn(isize) -> u32;
type C1 = unsafe extern "system" fn(isize, isize) -> i32;
type C2 = unsafe extern "system" fn(isize, isize, isize) -> i32;
type C3 = unsafe extern "system" fn(isize, isize, isize, isize) -> i32;
type CF = unsafe extern "system" fn(isize, f32) -> i32;
type C3F = unsafe extern "system" fn(isize, f32, f32, f32) -> i32;
type CIF = unsafe extern "system" fn(isize, isize, f32) -> i32;
unsafe fn vslot(o: isize, n: usize) -> usize { unsafe { *(*(o as *const *const usize)).add(n) } }
fn c0(o: isize, n: usize) { if o != 0 { unsafe { transmute::<usize, C0>(vslot(o, n))(o); } } }
fn c1(o: isize, n: usize, a: isize) -> i32 { unsafe { transmute::<usize, C1>(vslot(o, n))(o, a) } }
fn c2(o: isize, n: usize, a: isize, b: isize) -> i32 { unsafe { transmute::<usize, C2>(vslot(o, n))(o, a, b) } }
fn c3(o: isize, n: usize, a: isize, b: isize, c: isize) -> i32 { unsafe { transmute::<usize, C3>(vslot(o, n))(o, a, b, c) } }
fn cf(o: isize, n: usize, a: f32) -> i32 { unsafe { transmute::<usize, CF>(vslot(o, n))(o, a) } }
fn c3f(o: isize, n: usize, a: f32, b: f32, c: f32) -> i32 { unsafe { transmute::<usize, C3F>(vslot(o, n))(o, a, b, c) } }
fn cif(o: isize, n: usize, a: isize, b: f32) -> i32 { unsafe { transmute::<usize, CIF>(vslot(o, n))(o, a, b) } }
fn ptr<T>(x: &mut T) -> isize { x as *mut T as isize }

// ITextDocument: 0 QueryInterface, 2 Release, 18 Freeze, 19 Unfreeze, 22 Undo, 24 Range. ITextRange: 18 GetFont, 19 SetFont, 28 SetRange.
// ITextFont: 7 GetDuplicate, 11 Reset, 19 SetBackColor, 21 SetBold, 25 SetForeColor, 27 SetHidden, 31 SetItalic, 37 SetName, 47 SetSize.
fn new_range() -> isize { let mut r: isize = 0; c3(DOC.load(Relaxed), 24, 0, 0, ptr(&mut r)); r }
// Приостановить/возобновить запись в историю Ctrl+Z: иначе стилизация засоряет историю и сбивает курсор при отмене.
fn undo_ctl(v: isize) { c2(DOC.load(Relaxed), 22, v, 0); }

// Заготовки стилей: дубликат шрифта, у которого после Reset(tomUndefined) определено только заданное. SetFont такой заготовки меняет
// только заданные свойства. Одна заготовка - много диапазонов: без выделения/освобождения шрифта на каждый вызов и с одним обновлением экрана.
type Spec = (isize, isize, isize, f32, &'static str, isize, isize); // жирный, курсив, скрыт, размер пт (0 - не менять), имя, цвет текста, цвет фона
fn lcol() -> isize { if DARK.load(Relaxed) { 0x7BC0E5 } else { 0x00679A } } // COLORREF: подпись языка у блока кода - жёлтая ночью, янтарная днём (читается на обеих заливках)
fn hcol() -> isize { if DARK.load(Relaxed) { 0xF0BE8C } else { 0xAA6428 } } // COLORREF: ночью пастельный голубой, днём потемнее
fn build_templates() {
    let (r, mut f): (isize, isize) = (new_range(), 0); // out-параметры COM пишут 8 байт: тип обязан быть isize
    c1(r, 18, ptr(&mut f)); // GetFont
    let c = |i| th(i) as isize;
    let mut specs: Vec<Spec> = vec![(0, 0, 0, base_pt(), UI, c(1), c(0))];
    specs.extend(HEADING_SCALE.iter().map(|s| (TRUE, U, U, base_pt() * s, "", hcol(), U))); // заголовки нежно-голубым
    specs.extend([(TRUE, U, U, 0.0, "", U, U), (U, TRUE, U, 0.0, "", U, U), (U, U, U, 0.0, CODE, c(3), c(2)), (TRUE, U, U, 9.0, CODE, lcol(), U), (U, U, TRUE, 0.0, "", U, U), (TRUE, TRUE, U, 0.0, "", U, U), (U, TRUE, U, 0.0, "", U, U), (U, U, U, 0.0, "", c(4), U), (U, U, U, 0.0, "", c(5), U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", U, U),
        (U, U, 0, 1.0, "", c(0), U), (U, U, U, base_pt() * 1.4, "", U, U), (U, U, U, 2.0, "", U, U)]); // строка таблицы: 1 пт цветом фона и НЕ скрытая (иначе после разворачивания раздела строки остаются в T_HIDE и схлопываются); первый символ ("|") крупнее и задаёт высоту строки, у разделителя - тонкую
    specs.extend((0..5).map(|k| (TRUE, U, U, 0.0, "", co_color(k) as isize, U)));
    specs.extend([(U, U, U, 0.0, "Cambria Math", U, U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", 0x202020, 0x3BEBFF), (U, U, U, 0.0, CODE, c(3), U), (U, U, U, 0.0, "", c(0), U)]); // по порядку T_MATH..T_CBMARK; T_MARK: тёмный текст на жёлтом; T_CB: блок кода (фон заливает decorate); T_CBMARK: цвет фона
    for (i, (b, it, h, sz, name, fc, bc)) in specs.into_iter().enumerate() {
        let mut t: isize = 0;
        c1(f, 7, ptr(&mut t)); // GetDuplicate
        c1(t, 11, U); // Reset(tomUndefined)
        for (slot, v) in [(21, b), (31, it), (27, h), (25, fc), (19, bc)] { if v != U { c1(t, slot, v); } }
        if sz > 0.0 { cf(t, 47, sz); }
        if !name.is_empty() { let s = unsafe { SysAllocString(w(name).as_ptr()) }; c1(t, 37, s as isize); unsafe { SysFreeString(s) }; }
        if matches!(i, T_BASE | T_DONE | T_STRIKE) { c1(t, 53, if i == T_BASE { 0 } else { TRUE }); } // база сбрасывает и зачёркивание: иначе после снятия чекбокса/удаления ~~ оно остаётся // SetStrikeThrough: следующий за SetSpacing/GetStrikeThrough метод ITextFont (индекс по порядку tom.h, как и остальные)
        if matches!(i, T_BASE | T_LINK | T_UNDER) { c1(t, 59, (i != T_BASE) as isize); } // то же для подчёркивания // SetUnderline(tomSingle=1): индекс по порядку tom.h после SetSuperscript; не проверено на Windows
        // SetSubscript 55 / SetSuperscript 57: по порядку методов tom.h после SetStrikeThrough 53 (как 59 SetUnderline); не проверено на Windows. База сбрасывает оба.
        if matches!(i, T_BASE | T_SUB) { c1(t, 55, (i == T_SUB) as isize * TRUE); }
        if matches!(i, T_BASE | T_SUP) { c1(t, 57, (i == T_SUP) as isize * TRUE); }
        let old = TPL[i].swap(t, Relaxed);
        if old != 0 { c0(old, 2); }
    }
    c0(f, 2); c0(r, 2);
}
// Абзацы [s, e): отступы в пунктах (ITextPara 42 SetIndents(первая строка ОТНОСИТЕЛЬНО левого, левый, правый)) и интервал после (45 SetSpaceAfter).
// ITextRange::GetPara - 20. left > 0 даёт "висячий" отступ: первая строка с нуля, остальные под текстом пункта. Индексы сверены с windows-docs-rs.
fn para(s: usize, e: usize, left: f32, after: f32) {
    let (r, mut p) = (RNG.load(Relaxed), 0isize);
    c2(r, 28, s as isize, e as isize);
    c1(r, 20, ptr(&mut p));
    c3f(p, 42, if left > 0.0 { -left } else { 0.0 }, left, 0.0);
    cf(p, 45, after);
    cif(p, 43, 0, 0.0); // SetLineSpacing(tomLineSpaceSingle): сброс; у заголовка блока кода интервал задаёт hdr_line
    c0(p, 2);
}
// Строка-заголовок блока кода (```язык) выше обычной, чтобы кнопка копирования целиком лежала внутри неё: заливка соседней строки не ложится на кнопку.
// ITextPara 43 SetLineSpacing(правило, пт); правило 3 = tomLineSpaceAtLeast. Индекс по порядку tom.h (между SetIndents 42 и SetSpaceAfter 45); не проверено на Windows.
fn hdr_line(s: usize, e: usize) {
    let (r, mut p) = (RNG.load(Relaxed), 0isize);
    c2(r, 28, s as isize, e as isize);
    c1(r, 20, ptr(&mut p));
    cif(p, 43, 3, base_pt() * 1.9);
    c0(p, 2);
}
// Размер шрифта диапазона в пунктах, остальное не трогаем (дубликат шрифта с неопределёнными свойствами, как в заготовках).
fn fsize(s: usize, e: usize, pt: f32) {
    let (r, mut f, mut t) = (RNG.load(Relaxed), 0isize, 0isize);
    c2(r, 28, s as isize, e as isize);
    c1(r, 18, ptr(&mut f));
    c1(f, 7, ptr(&mut t));
    c1(t, 11, U);
    cf(t, 47, pt);
    c1(r, 19, t);
    c0(t, 2); c0(f, 2);
}
// Применить заготовку k к [s, e).
fn fmt(s: usize, e: usize, k: usize) { if e > s { c2(RNG.load(Relaxed), 28, s as isize, e as isize); c1(RNG.load(Relaxed), 19, TPL[k].load(Relaxed)); } }

fn set_editor_text(s: &str) {
    // RichEdit хранит перевод строки как \r; приводим сами, чтобы наши индексы совпадали с его индексами 1:1.
    let t = w(&s.replace("\r\n", "\r").replace('\n', "\r"));
    send(EM_SETTEXTEX, &[0u32, CP_UTF16] as *const u32 as usize, t.as_ptr() as isize);
}

// GT_RAWTEXT: текст ровно как в памяти, индексы гарантированно совпадают с индексами TOM и EM_*.
fn get_editor_text() -> Vec<u16> {
    let len = send(EM_GETTEXTLENGTHEX, &[GTL_NUMCHARS, CP_UTF16] as *const u32 as usize, 0).max(0) as usize;
    let mut buf = vec![0u16; len + 1];
    let gt = TextEx { cb: (buf.len() * 2) as u32, flags: GT_RAWTEXT, codepage: CP_UTF16, def_char: null(), used_def: null_mut() };
    let got = send(EM_GETTEXTEX, &gt as *const TextEx as usize, buf.as_mut_ptr() as isize).max(0) as usize;
    buf.truncate(got);
    buf
}

// Свободное имя в папке: "стем.расш", затем "стем 2.расш" и так далее.
fn uniq(d: &Path, stem: &str, ext: &str) -> PathBuf { (1..).map(|n| d.join(if n == 1 { format!("{stem}{ext}") } else { format!("{stem} {n}{ext}") })).find(|p| !p.exists()).unwrap() }
// Атомарное сохранение: tmp рядом + rename (std на Windows делает MoveFileExW с REPLACE_EXISTING),
// sync_all до rename: иначе после сбоя питания можно получить пустой файл.
// Файл, пришедший от второго запуска (WM_COPYDATA): окно разворачивается из мини-режима, файл открывается и выбирается в дереве, окно выходит вперёд.
fn open_ext(p: PathBuf) {
    if MINION.load(Relaxed) { leave_mini(); } // до открытия: в мини-режиме дерево пустое
    if p.is_file() { open_file(p.clone()); let h = find_item(tmsg(0x110A, 0, 0), &p); if h != 0 { tmsg(0x110B, 9, h); } }
    unsafe { let m = MAIN.load(Relaxed); if IsIconic(m) != 0 { ShowWindow(m, 9); } SetForegroundWindow(m); }
}
// При возврате в окно: файл на диске изменили снаружи. Без правок в редакторе - тихо перечитываем (позиция и прокрутка сохраняются); с правками - спрашиваем.
fn disk_check() {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let Some(p) = CUR.lock().unwrap().clone() else { return };
    let m = mtime(&p);
    if m == 0 || m == MTIME.load(Relaxed) || BUSY.swap(true, Relaxed) { return; }
    let keep = send(EM_GETMODIFY, 0, 0) != 0 && !ask(&format!("«{}» изменён вне Jot. Загрузить версию с диска? Несохранённые правки будут потеряны.", p.file_name().unwrap_or_default().to_string_lossy()));
    if keep { MTIME.store(m, Relaxed); } else { // "Нет": остаёмся со своим текстом, он перезапишет файл при сохранении
        let (s, mut top) = (sel(), [0i32; 2]);
        send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
        load(p);
        let n = get_editor_text().len();
        set_sel((s[0].max(0) as usize).min(n), (s[1].max(0) as usize).min(n));
        send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize);
    }
    BUSY.store(false, Relaxed);
}
// Запись через временный файл рядом: сбой посреди записи оставляет прежний файл целым (fs::write сначала обрезает его). Файл ".tmp" не показывается деревом (только md/txt).
fn write_atomic(p: &Path, d: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut t = p.as_os_str().to_owned();
    t.push(".tmp");
    let t = PathBuf::from(t);
    let r = (|| { let mut f = std::fs::File::create(&t)?; f.write_all(d)?; f.sync_all()?; std::fs::rename(&t, p) })();
    if r.is_err() { let _ = std::fs::remove_file(&t); }
    r
}
// Время изменения файла на диске, которое мы видели последним (при чтении и записи): расхождение при возврате в окно = файл изменили снаружи (синхронизация, другой редактор).
static MTIME: AtomicI64 = AtomicI64::new(0);
fn mtime(p: &Path) -> i64 { std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as i64) }
fn flush() -> bool { send(EM_GETMODIFY, 0, 0) == 0 || save_file() } // true - несохранённого не осталось; иначе текст нельзя заменять или выбрасывать
fn save_file() -> bool {
    let text = String::from_utf16_lossy(&get_editor_text()).replace('\r', "\n");
    let cur = CUR.lock().unwrap().clone();
    let path = match cur {
        Some(p) => p,
        // Ничего не открыто, а текст набран: создаём заметку в корне, чтобы набранное не пропало (только чтение запрещало бы ввод и стилизацию через TOM).
        None if !text.trim().is_empty() => {
            let p = uniq(ROOT.get().unwrap(), "Новая заметка", ".md");
            *CUR.lock().unwrap() = Some(p.clone());
            title_sync();
            p
        }
        None => return true,
    };
    let r = write_atomic(&path, text.as_bytes());
    match r { Ok(()) => { MTIME.store(mtime(&path), Relaxed); send(EM_SETMODIFY, 0, 0); set_title("сохранено"); true } Err(e) => { error_box(&format!("Не удалось сохранить: {e}")); false } }
}

// Маркер из m одинаковых символов ch в [from, to): ровно вся серия (``` не режется на `, *** не режется на ** и *).
fn mark(t: &[u16], from: usize, to: usize, ch: u16, m: usize) -> Option<usize> {
    (from..(to + 1).saturating_sub(m)).find(|&i| (0..m).all(|k| t[i + k] == ch) && (i == 0 || t[i - 1] != ch) && (i + m >= t.len() || t[i + m] != ch))
}

// Ссылки [текст](url) и [[вики]]: (начало "[", начало текста, конец текста, конец всей ссылки). Общий разбор для стилизации и Ctrl+клика.
fn link_spans(t: &[u16], from: usize, to: usize) -> Vec<(usize, usize, usize, usize)> {
    let find = |a: usize, ch: u16| (a..to).find(|&i| t[i] == ch);
    let (mut v, mut i) = (vec![], from);
    while i < to {
        if t[i] != 91 { i += 1; continue; }
        let found = if i + 1 < to && t[i + 1] == 91 { (i + 2..to.saturating_sub(1)).find(|&j| t[j] == 93 && t[j + 1] == 93).map(|j| (i + 2, j, j + 2)) }
            else { find(i + 1, 93).filter(|&j| j + 1 < to && t[j + 1] == 40).and_then(|j| find(j + 2, 41).map(|k| (i + 1, j, k + 1))) };
        match found { Some((a, b, e)) if b > a => { v.push((i, a, b, e)); i = e; } _ => i += 1 }
    }
    v
}
// Текст синий с подчёркиванием, служебные части скрыты вне курсора.
fn links(t: &[u16], from: usize, to: usize, show: bool) {
    for (i, a, b, e) in link_spans(t, from, to) { fmt(a, b, T_LINK); if !show { fmt(if i > from && t[i - 1] == 33 { i - 1 } else { i }, a, T_HIDE); fmt(b, e, T_HIDE); } } // "!" встраивания ![[файл]] скрывается вместе со скобками
}

// Голые адреса http://, https://, www.: тот же стиль ссылки. Конец - пробел или <>", без завершающей пунктуации; адреса внутри [т](url) пропускаются.
fn auto_urls(t: &[u16], from: usize, to: usize) -> Vec<(usize, usize)> {
    let (sp, pf) = (link_spans(t, from, to), ["http://", "https://", "www."].map(|p| p.encode_utf16().collect::<Vec<u16>>()));
    let (mut v, mut i) = (vec![], from);
    while i < to {
        let plen = if i == from || t[i - 1] <= 32 || matches!(t[i - 1], 40 | 60 | 34 | 39) { pf.iter().find(|p| t[i..to].starts_with(p)).map_or(0, |p| p.len()) } else { 0 };
        if plen == 0 { i += 1; continue; }
        let mut e = (i..to).find(|&j| t[j] <= 32 || matches!(t[j], 60 | 62 | 34)).unwrap_or(to);
        while e > i && matches!(t[e - 1], 46 | 44 | 59 | 58 | 33 | 63 | 41 | 39) { e -= 1; }
        if e > i + plen && !sp.iter().any(|s| i >= s.0 && i < s.3) { v.push((i, e)); }
        i = e.max(i + 1);
    }
    v
}
// <u>текст</u>: подчёркивание, теги скрыты вне курсора.
fn under(t: &[u16], from: usize, to: usize, show: bool) {
    let (o, c): (Vec<u16>, Vec<u16>) = ("<u>".encode_utf16().collect(), "</u>".encode_utf16().collect());
    let find = |a: usize, p: &[u16]| (a..(to + 1).saturating_sub(p.len())).find(|&i| t[i..].starts_with(p));
    let mut i = from;
    while let Some(a) = find(i, &o) {
        let Some(b) = find(a + 3, &c) else { break };
        fmt(a + 3, b, T_UNDER);
        if !show { fmt(a, a + 3, T_HIDE); fmt(b, b + 4, T_HIDE); }
        i = b + 4;
    }
}
// Формулы \(..\) и \[..\]: шрифт формулы, _{..}/^{..} (или один символ) - нижний/верхний индекс через TOM; служебные символы скрыты вне каретки.
// Формула с позиции i: \(..\), \[..\], $..$, $$..$$. Возвращает (длина ограничителя, начало закрывающего).
// У "$" внутри краёв нет пробелов, а после закрывающего нет буквы и цифры: "$5 и $10", "$HOME/$USER" - не формулы.
fn math_at(t: &[u16], i: usize, to: usize) -> Option<(usize, usize)> {
    let at = |j: usize| if j < to { t[j] } else { 0 };
    if t[i] == 92 && matches!(at(i + 1), 40 | 91) {
        let close = if at(i + 1) == 40 { 41 } else { 93 };
        return (i + 2..to.saturating_sub(1)).find(|&j| t[j] == 92 && t[j + 1] == close).map(|e| (2, e));
    }
    if t[i] != 36 || i > 0 && matches!(t[i - 1], 92 | 36) { return None; }
    let n = 1 + (at(i + 1) == 36) as usize;
    if matches!(at(i + n), 0 | 32 | 36) { return None; }
    let e = (i + n + 1..to).find(|&j| t[j] == 36 && t[j - 1] != 92)?;
    (t[e - 1] != 32 && (n == 1 || at(e + 1) == 36) && !char::from_u32(at(e + n) as u32).is_some_and(char::is_alphanumeric)).then_some((n, e))
}
fn math(t: &[u16], from: usize, to: usize, show: bool) {
    let cmds: Vec<Vec<u16>> = ["\\text", "\\mathrm"].iter().map(|s| s.encode_utf16().collect()).collect();
    let hide = |a: usize, b: usize| if !show { fmt(a, b, T_HIDE); };
    let mut i = from;
    while i < to {
        let Some((n, e)) = math_at(t, i, to) else { i += 1; continue };
        fmt(i + n, e, T_MATH);
        hide(i, i + n); hide(e, e + n);
        let mut j = i + n;
        while j < e {
            if matches!(t[j], 94 | 95) && j + 1 < e {
                let brace = t[j + 1] == 123;
                let (a, b) = if brace { (j + 2, (j + 2..e).find(|&x| t[x] == 125).unwrap_or(e)) } else { (j + 1, j + 2) };
                fmt(a, b, if t[j] == 95 { T_SUB } else { T_SUP });
                hide(j, a);
                j = b; // закрывающую "}" скроет общая ветка ниже
            } else if let Some(c) = cmds.iter().find(|c| t[j..e].starts_with(c)) { hide(j, j + c.len()); j += c.len(); }
            else { if matches!(t[j], 123 | 125) { hide(j, j + 1); } j += 1; }
        }
        i = e + n;
    }
}
// Строка таблицы "| a | b |": ячейки без краевых пробелов. Разделитель - все ячейки из "-" и ":".
fn cells(t: &[u16], a: usize, b: usize) -> Option<Vec<&[u16]>> {
    let e = (a..b).rev().find(|&i| t[i] != 32)? + 1;
    (e > a + 1 && t[a] == 124 && is_pipe(t, e - 1)).then(|| (a + 1..e).filter(|&i| is_pipe(t, i)).scan(a + 1, |from, i| Some(&t[std::mem::replace(from, i + 1)..i])).map(|c| {
        let st = c.iter().position(|&x| x != 32).unwrap_or(c.len());
        &c[st..c.iter().rposition(|&x| x != 32).map_or(st, |i| i + 1)]
    }).collect())
}
fn is_pipe(t: &[u16], i: usize) -> bool { t[i] == 124 && (i == 0 || t[i - 1] != 92) } // граница ячеек; "\|" - обычный символ
fn is_sep(c: &[&[u16]]) -> bool { c.iter().all(|x| !x.is_empty() && x.iter().all(|&ch| ch == 45 || ch == 58)) }

// Прогон текста ячейки: (текст, флаги: 1 жирный, 2 курсив, 4 код, 8 ссылка, 16 зачёркнутый; адрес). Те же маркеры, что в тексте.
type Run = (Vec<u16>, u16, Option<String>); // 128 - <u>, 256 - ==
fn runs(s: &[u16], hdr: bool) -> Vec<Run> {
    let (mut v, mut cur, mut fl, mut i, mut m): (Vec<Run>, Vec<u16>, u16, usize, bool) = (vec![], vec![], 0, 0, false); // m - внутри формулы
    let mut end = (usize::MAX, 0); // закрывающий "$" открытой формулы и его длина
    while i < s.len() {
        let (c, k) = (s[i], s[i..].iter().take_while(|&&x| x == s[i]).count());
        if i == end.0 || !m && fl & 4 == 0 && s[i] == 36 && math_at(s, i, s.len()).is_some() {
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            if i == end.0 { m = false; i += end.1; } else if let Some((n, e)) = math_at(s, i, s.len()) { m = true; end = (e, n); i += n; }
            continue;
        }
        if !m && c == 92 && s.get(i + 1) == Some(&124) { cur.push(124); i += 2; continue; } // "\|" показывается как "|"
        // Формула в ячейке: те же правила, что math() для текста (индексы 32 - нижний, 64 - верхний); \( \) и { } не показываются.
        if fl & 4 == 0 && c == 92 && matches!(s.get(i + 1), Some(40 | 41 | 91 | 93)) { if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); } m = matches!(s[i + 1], 40 | 91); i += 2; continue; }
        if m && c == 92 { let sl = String::from_utf16_lossy(&s[i..s.len().min(i + 8)]); if let Some(p) = ["\\text", "\\mathrm"].iter().find(|p| sl.starts_with(**p)) { i += p.len(); continue; } }
        if m && matches!(c, 123 | 125) { i += 1; continue; }
        if m && matches!(c, 94 | 95) && i + 1 < s.len() {
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            let (a, b, nx) = if s[i + 1] == 123 { let b = s[i + 2..].iter().position(|&x| x == 125).map_or(s.len(), |p| i + 2 + p); (i + 2, b, (b + 1).min(s.len())) } else { (i + 1, i + 2, i + 2) };
            v.push((s[a..b].to_vec(), fl | if c == 95 { 32 } else { 64 }, None));
            i = nx; continue;
        }
        if fl & 4 == 0 { if let Some(l) = ["<u>", "</u>"].iter().position(|p| String::from_utf16_lossy(&s[i..s.len().min(i + 4)]).starts_with(p)) {
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            fl ^= 128; i += 3 + l; continue;
        } }
        let bit = match (c, k) { (61, 2) => 256, (96, _) => 4, (42, 1) => 2, (42, 2) => 1, (42, 3) => 3, (126, 2) => 16, _ => 0 };
        if bit != 0 && (fl & 4 == 0 || c == 96) { // внутри кода работает только закрывающая `
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            fl ^= bit; i += k; continue;
        }
        if c == 91 && fl & 4 == 0 {
            if let Some(&(_, a, b, e)) = link_spans(s, i, s.len()).first().filter(|x| x.0 == i) {
                if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
                v.push((s[a..b].to_vec(), fl | 8, (s[i + 1] != 91).then(|| String::from_utf16_lossy(&s[b + 2..e - 1]))));
                i = e; continue;
            }
        }
        cur.push(c); i += 1;
    }
    if !cur.is_empty() { v.push((cur, fl, None)); }
    if hdr { for r in &mut v { r.1 |= 1; } } // заголовок жирный поверх остального (*** в заголовке не снимает жирность)
    v
}

// Callout: цитата, первая строка которой "> [!тип]". Возвращает (вид, это первая строка?) для строки абзаца ps любой строки блока цитаты.
fn callout(t: &[u16], ps: usize) -> Option<(usize, bool)> {
    let mut s = ps;
    while s > 0 {
        let p = pstart(t, s - 1);
        if !t[p..s - 1].starts_with(&[62, 32]) { break; }
        s = p;
    }
    let l = &t[s..eol(t, s)];
    let j = l.iter().position(|&c| c == 93).filter(|_| l.starts_with(&[62, 32, 91, 33]))?;
    let word = String::from_utf16_lossy(&l[4..j]).to_lowercase();
    Some((KINDS.iter().position(|k| k.0.split(' ').any(|x| x == word)).unwrap_or(4), s == ps))
}

// Строка-линия: три и более одинаковых "-", "*" или "_".
fn is_rule(l: &[u16]) -> bool { l.len() >= 3 && matches!(l[0], 45 | 42 | 95) && l.iter().all(|&c| c == l[0]) }
// Список: начало текста пункта (после "- ", "* ", "+ ", "1. ", "1) " и после "[ ] " у чекбокса) с учётом отступа из пробелов.
fn list_marker(t: &[u16], a: usize, e: usize) -> Option<usize> {
    let i = a + (a..e).take_while(|&j| t[j] == 32).count();
    if i + 1 < e && matches!(t[i], 45 | 42 | 43) && t[i + 1] == 32 {
        let task = e >= i + 6 && t[i + 2] == 91 && matches!(t[i + 3], 32 | 120 | 88) && t[i + 4..i + 6] == [93, 32];
        return Some(if task { i + 6 } else { i + 2 });
    }
    let d = (i..e).take_while(|&j| (48..58).contains(&t[j])).count();
    (d > 0 && d < 10 && i + d + 1 < e && matches!(t[i + d], 46 | 41) && t[i + d + 1] == 32).then_some(i + d + 2)
}

// Парные маркеры в строке: содержимое получает заготовку k, сами маркеры скрываются, если курсор не в строке.
fn inline(t: &[u16], from: usize, to: usize, show: bool, (ch, m): (u16, usize), k: usize) {
    let mut i = from;
    while let Some(a) = mark(t, i, to, ch, m) {
        let Some(b) = mark(t, a + m, to, ch, m) else { break };
        if b > a + m {
            fmt(a + m, b, k);
            if !show { fmt(a, a + m, T_HIDE); fmt(b, b + m, T_HIDE); }
        }
        i = b + m;
    }
}

fn sel() -> [i32; 2] { let mut r = [0i32; 2]; send(EM_EXGETSEL, 0, r.as_mut_ptr() as isize); r }
fn lines_key(r: [i32; 2]) -> i64 {
    let (a, b) = (r[0].min(r[1]).max(0) as usize, r[0].max(r[1]).max(0) as usize);
    (send(EM_LINEFROMCHAR, a, 0) as i64) << 32 | send(EM_LINEFROMCHAR, b, 0) as i64
}
fn eol(t: &[u16], from: usize) -> usize { (from..t.len()).find(|&i| t[i] == 13).unwrap_or(t.len()) }
fn pstart(t: &[u16], c: usize) -> usize { t[..c.min(t.len())].iter().rposition(|&x| x == 13).map_or(0, |i| i + 1) } // начало абзаца с позицией c (абзацы разделены \r = 13)

// Блоки стилизации: (начало, конец, Some((конец первой строки, начало последней)) для блока кода ```...```).
// Блок есть, только если есть закрывающий ```: пока его нет, ничего не происходит (строки остаются обычными, без заливки).
// Кандидат в ограждение: строка начинается с ``` (возможно после пробелов), в хвосте нет обратных кавычек (иначе ```код``` - инлайн-код); "голый" - в хвосте только пробелы.
// Открывающий - любой кандидат, закрывающий - только голый. Кандидат с языком (```bash) при открытом блоке считается началом нового блока,
// а не закрытием: новый ``` не "крадёт" закрывающий у блоков ниже.
type Unit = (usize, usize, Option<(usize, usize)>);
fn lines_of(t: &[u16]) -> Vec<(usize, usize)> {
    let (mut v, mut ls) = (vec![], 0);
    loop { let le = eol(t, ls); v.push((ls, le)); if le >= t.len() { break; } ls = le + 1; }
    v
}
fn fences(t: &[u16], lines: &[(usize, usize)]) -> Vec<(usize, bool)> {
    (0..lines.len()).filter_map(|i| { let (a, b) = lines[i]; { let o = m_at(t, a); (b >= o + 3 && t[o..o + 3] == [96, 96, 96] && !t[o + 3..b].contains(&96)).then(|| (i, t[o + 3..b].iter().all(|&c| c == 32))) } }).collect()
}
// Пары ограждений ```: (начало открывающей строки, начало закрывающей); (o, o) - "сирота" (открывающий без пары). Пары запоминаются и
// сдвигом переносятся через правки: удаление одного ``` не переспаривает все блоки ниже, а набираемый ``` не "крадёт" закрывающий у чужих.
// Свободные кандидаты (новые и сироты) парятся по порядку; если их нечётно, одна лишняя строка - сирота: старая, иначе та, где была правка.
type Fx = Vec<(usize, usize)>;
fn mkpairs(t: &[u16], lines: &[(usize, usize)], old: &[(usize, usize)], edit: Option<(usize, usize)>) -> Fx {
    let cand = fences(t, lines);
    let at = |s: usize| cand.binary_search_by_key(&s, |&(i, _)| lines[i].0).ok();
    let (mut used, mut orph, mut out) = (vec![false; cand.len()], vec![], vec![]);
    for &(o, c) in old { // переносимые пары: оба конца ещё кандидаты, закрывающий голый; всё внутри пары - содержимое
        let (Some(i), Some(j)) = (at(o), at(c)) else { continue };
        if used[i] { continue; }
        if i == j { orph.push(i); } else if i < j && cand[j].1 && !used[j] { used[i..=j].fill(true); out.push((i, j)); }
    }
    let mut rest: Vec<usize> = (0..cand.len()).filter(|&k| !used[k]).collect();
    if rest.len() % 2 == 1 {
        let hit: Vec<usize> = rest.iter().copied().filter(|&k| { let (a, b) = lines[cand[k].0]; edit.is_some_and(|(x, y)| a <= y && b >= x) }).collect();
        if let Some(d) = rest.iter().copied().find(|k| orph.contains(k)).or_else(|| (hit.len() == 1).then(|| hit[0])) { rest.retain(|&k| k != d); out.push((d, d)); }
    }
    let mut open = None;
    for k in rest {
        match open { Some(o) if cand[k].1 => { out.push((o, k)); open = None; } _ => { if let Some(o) = open { out.push((o, o)); } open = Some(k); } }
    }
    if let Some(o) = open { out.push((o, o)); }
    out.sort();
    out.into_iter().map(|(i, j)| (lines[cand[i].0].0, lines[cand[j].0].0)).collect()
}
fn units(lines: &[(usize, usize)], st: &[(usize, usize)]) -> Vec<Unit> {
    let line = |s: usize| lines.binary_search_by_key(&s, |l| l.0).ok();
    let mut end = vec![None; lines.len()];
    for &(o, c) in st { if let (Some(i), Some(j)) = (line(o), line(c)) { if i < j { end[i] = Some(j); } } }
    let (mut out, mut i) = (vec![], 0);
    while i < lines.len() {
        let (a, b) = lines[i];
        match end[i] { Some(j) => { out.push((a, lines[j].1, Some((b, lines[j].0)))); i = j + 1; } None => { out.push((a, b, None)); i += 1; } }
    }
    out
}

// Блоки для перекраски: пересекающие изменённый фрагмент и строки старого/нового выделения плюс те, которых не было в старом тексте
// (сменилась структура ```: иначе текст ниже остаётся окрашенным по-старому). Блоки после правки сопоставляются со старыми сдвигом на delta.
// Возвращает ещё и пары ограждений нового текста. full - весь документ (загрузка, смена темы).
fn dirty(old: &[u16], text: &[u16], sel: (usize, usize), psel: (usize, usize), pst: &[(usize, usize)], full: bool) -> (Vec<Unit>, Fx) {
    let n = text.len();
    let pre = text.iter().zip(old).take_while(|(a, b)| a == b).count();
    let suf = text[pre..].iter().rev().zip(old[pre..].iter().rev()).take_while(|(a, b)| a == b).count();
    let changed = n != old.len() || pre < n; // текст не менялся: только строки выделения
    let delta = n as isize - old.len() as isize;
    let map = |x: usize| if x < pre { Some(x) } else if x >= old.len() - suf { Some((x as isize + delta) as usize) } else { None }; // None: конец пары в изменённой зоне
    let lines = lines_of(text); // один раз на проход: раньше новый текст разбивался на строки заново в mkpairs и units
    let st = mkpairs(text, &lines, &pst.iter().filter_map(|&(o, c)| Some((map(o)?, map(c)?))).collect::<Vec<_>>(), changed.then_some((pre, n - suf)));
    if full { return (units(&lines, &st), st); }
    let psel = (psel.0.min(n), psel.1.min(n));
    // Отдельные интервалы, а не их оболочка: клик далеко не перекрашивает всё между ними. Единицу с кареткой не трогаем, если выделение то же:
    // иначе правка вдали от каретки (клик по чекбоксу) прокручивала бы текст к ней.
    let mut iv = if sel != psel { vec![sel, psel] } else { vec![] };
    if changed { iv.push((pre, n - suf)); }
    let sh = |x: usize| if x >= n - suf { (x as isize - delta) as usize } else { x };
    if !changed { let st = pst.to_vec(); return (units(&lines, &st).into_iter().filter(|&(a, b, _)| iv.iter().any(|&(x, y)| a <= y && b >= x)).collect(), st); }
    let known: HashSet<_> = units(&lines_of(old), pst).into_iter().map(|(a, b, f)| (a, b, f.is_some())).collect();
    (units(&lines, &st).into_iter().filter(|&(a, b, f)| iv.iter().any(|&(x, y)| a <= y && b >= x) || !known.contains(&(sh(a), sh(b), f.is_some()))).collect(), st)
}

// Перестилизация только затронутого окна: изменённый фрагмент + строки старого и нового выделения (full - весь документ).
// Формат вставленного Enter'ом текста наследуется от соседа, поэтому окно сбрасывается заготовкой T_BASE и красится заново.
static ROWH: LazyLock<Mutex<HashMap<usize, u32>>> = LazyLock::new(Default::default);
static UNITK: LazyLock<Mutex<HashMap<usize, u64>>> = LazyLock::new(Default::default); // абзац (начало) -> отпечаток (текст, показана ли разметка), с которым он уже оформлен
fn restyle(full: bool) {
    if DOC.load(Relaxed) == 0 || IN_RESTYLE.swap(true, Relaxed) { return; }
    let (rich, mut tb, av) = (RICH.load(Relaxed), None::<Tb>, avail(RICH.load(Relaxed)));
    let mut top = [0i32; 2]; // прокрутка в пикселях (POINT): точнее строк, когда высоты строк разные
    send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
    undo_ctl(TOM_SUSPEND);
    let mut frozen: i32 = 0; // ITextDocument::Freeze(long *): здесь именно 4 байта
    c1(DOC.load(Relaxed), 18, ptr(&mut frozen)); // Freeze: одно обновление экрана на всю пачку
    send(EM_SETEVENTMASK, 0, 0);
    let was_modified = send(EM_GETMODIFY, 0, 0);
    let dpi = unsafe { GetDpiForWindow(RICH.load(Relaxed)) }.max(96) as f32;
    let s = sel();
    let text = get_editor_text();
    let n = text.len();
    let (lo, hi) = (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize);
    let in_tbl = { let ps = pstart(&text, lo); !in_code(ps) && cells(&text, ps, eol(&text, ps)).is_some() }; // каретка в строке таблицы (in_table_row тут не годится: замок PREV уже наш)
    let mut prev = PREV.lock().unwrap();
    let (plo, phi) = (prev.1, prev.2);
    let same = text == prev.0; // текст не менялся (клик, смена выделения)
    let breaks = |t: &[u16]| t.iter().filter(|&&c| c == 13 || c == 62).count(); // абзацы и ">" (конец "<br>")
    let moved = !same && breaks(&text) != breaks(&prev.0); // число строк изменилось: всё ниже сдвинулось и перерисовывается целиком, при обычном наборе - нет (без дёрганья)
    let mut tspan: Vec<(usize, usize)> = vec![]; // строки таблиц, перестилизованные в этом проходе
    let mut stale: Vec<(usize, usize)> = vec![]; // участки, спрятанные свёрткой, которая изменилась или перестала действовать (убрали "#", сменился уровень): их формат сбрасывается, иначе текст остаётся скрытым навсегда
    { // свёрнутые заголовки едут вместе с текстом: всё правее места правки сдвигается на изменение длины
        let (pre, delta) = (text.iter().zip(&prev.0).take_while(|(a, b)| a == b).count(), n as isize - prev.0.len() as isize);
        let mp = |x: usize| (if x > pre { x as isize + delta } else { x as isize }).clamp(0, n as isize) as usize;
        let mut f = FOLD.lock().unwrap();
        let mut keep = vec![];
        for o in f.iter_mut() {
            let old = fold_range(&prev.0, *o).map(|(a, b)| (mp(a), mp(b)));
            if delta != 0 && *o > pre { *o = (*o as isize + delta).max(0) as usize; }
            let new = fold_range(&text, *o);
            if let Some(r) = old.filter(|&r| new != Some(r)) { stale.push(r); }
            // Убрали "#" у заголовка ниже свёрнутого раздела того же уровня: раздел "проглотил" бы его текст (граница раздела исчезла) и текст остался бы скрытым.
            // Такой раздел разворачивается: текст не должен пропадать.
            keep.push(!old.zip(new).is_some_and(|(r, x)| x.1 > r.1));
        }
        let mut k = keep.into_iter();
        f.retain(|_| k.next().unwrap_or(true));
    }
    let (mut todo, st) = dirty(&prev.0, &text, (lo, hi), (prev.1, prev.2), &prev.3, full);
    if !stale.is_empty() { let (all, mut have) = (units(&lines_of(&text), &st), todo.iter().map(|u| u.0).collect::<HashSet<usize>>()); for (a, b) in stale { for u in all.iter().filter(|u| u.0 <= b && u.1 >= a) { if have.insert(u.0) { todo.push(*u); } } } }
    if !full && !same { // изменилась строка таблицы: ширины столбцов и высоты меняются у всей группы (при смене одной лишь ячейки - только у строк старого и нового выделения)
        let all = units(&lines_of(&text), &st);
        let mut have: HashSet<usize> = todo.iter().map(|u| u.0).collect();
        for &(a, _, _) in todo.clone().iter().filter(|u| u.2.is_none()) {
            let prev_start = if a > 0 { pstart(&text, a - 1) } else { a };
            for n in [a, prev_start, eol(&text, a) + 1] {
                if n >= text.len() || cells(&text, n, eol(&text, n)).is_none() { continue; }
                for r in table_group(&text, n) { if have.insert(r.0) { if let Some(u) = all.iter().find(|u| u.0 == r.0 && u.2.is_none()) { todo.push(*u); } } }
            }
        }
    }
    let mut rowh = ROWH.lock().unwrap(); // высоты уже оформленных строк таблиц (начало абзаца -> размер): верны, пока текст прежний; полная перестилизация (свёртка, ширина окна) пересоздаёт
    let mut unitk = UNITK.lock().unwrap();
    if full || !same { rowh.clear(); unitk.clear(); }
    RNG.store(new_range(), Relaxed);
    // Новый файл: заготовка T_BASE ложится на весь документ одним вызовом, и простые абзацы (большая часть) пропускаются: десятки тысяч вызовов TOM на 1.5 МБ текста подвешивали окно.
    // Видимые строки таблиц и их положение до правок формата. Только видимые: pos() далёкого символа заставляет RichEdit сверстать весь документ (на большом файле - секунды на каждый клик).
    let (mut trows, mut ys) = (vec![], vec![]);
    // Только если нет ждущей перерисовки: иначе ValidateRect ниже отменил бы её (проход после Enter следует за проходом, сдвинувшим строки) и на экране остались бы старые линии.
    if !full && same && unsafe { GetUpdateRect(rich, null_mut(), 0) } == 0 {
        let (mut r0, mut c) = ([0i32; 4], [0i32; 2]);
        unsafe { GetClientRect(rich, &mut r0); }
        c[1] = r0[3];
        let v0 = send(EM_LINEINDEX, send(EM_GETFIRSTVISIBLELINE, 0, 0).max(0) as usize, 0).max(0) as usize;
        let v1 = send(EM_CHARFROMPOS, 0, c.as_ptr() as isize).max(0) as usize;
        let mut a = pstart(&text, v0.min(n));
        while a < n && a <= v1 { let e = eol(&text, a); if cells(&text, a, e).is_some() || is_rule(&text[a..e]) { trows.push((a, e)); ys.push(pos(a).1); } a = e + 1; }
    }
    for (us, ue, fence) in todo {
        let show = READ.load(Relaxed) || lo <= ue && hi >= us; // разметка видна, если блок пересекается с выделением
        let ue1 = (ue + 1).min(n); // конец абзаца включительно
        // Строка таблицы - до сброса в T_BASE (11 пт) и абзаца: иначе высота строк прыгает при каждом клике рядом с таблицей (быстрый путь из 0.rs)
        if let Some(c) = cells(&text, us, ue) {
            tspan.push((us, ue)); // строку таблицы рисует decorate, в том числе при правке (ячейка с кареткой рисуется исходным текстом); сырой остаётся только строка-разделитель
            if show && is_sep(&c) { fmt(us, ue1, T_BASE); fmt(us, ue, T_CODE); } else {
                if is_sep(&c) { fmt(us, ue1, T_TINY); fmt(us, us + 1, T_SEP); } else { // высоту строки задаёт первый символ: знак конца абзаца RichEdit в высоту строки с текстом не включает
                    let b = tb.get_or_insert_with(|| tb_new(rich, lo));
                    table_fit(b, &text, us, av);
                    let g = b.grp.as_ref().unwrap();
                    let hp = g.2[g.0.iter().position(|r| r.0 == us).unwrap()] as f32 * base_pt() + 2.0 * TV_PAD / 1.33; // 1.33 - высота строки Segoe UI в em
                    // Формат строки не менялся и высота та же (текст прежний, смена одной лишь ячейки): не трогаем RichEdit - любая правка формата вызывает его перекладку и кадр дёрганья при отпускании кнопки.
                    if rowh.get(&us) != Some(&hp.to_bits()) {
                        fmt(us, ue1, T_TINY); // с концом абзаца: после разворачивания раздела он остался бы скрытым и строки слиплись бы
                        fsize(us, us + 1, hp);
                        rowh.insert(us, hp.to_bits());
                    }
                }
            }
            continue;
        }
        // Абзац уже оформлен для этого текста и этого вида (разметка показана/скрыта): не трогаем RichEdit. Формат "то же самое" он всё равно считает правкой, а правки под Freeze
        // он при Unfreeze перерисовывает единым куском от самой верхней до самой нижней - так клик выше или ниже таблицы перерисовывал всё между старой и новой позицией.
        // Показ разметки важен только у абзацев, где она есть: у простого текста вид при каретке и без неё один и тот же.
        let line = &text[us..ue];
        let sd = show && (fence.is_some() || line.iter().any(|&c| c < 128 && b"#>*`~=[<$!_|\\".contains(&(c as u8))) || is_rule(line)); // ограждение кода: разметка (```) есть всегда
        let key = line.iter().fold(sd as u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100_0000_01B3));
        if unitk.get(&us) == Some(&key) { continue; }
        unitk.insert(us, key);
        fmt(us, ue1, T_BASE);
        para(us, ue1, 0.0, 0.0); // абзац тоже сбрасываем: отступ/интервал наследуются от соседа при Enter
        if let Some((first_le, last_ls)) = fence {
            let o = m_at(&text, us); // ограждение может стоять после пробелов (блок внутри пункта списка из чата)
            fmt(us, ue, T_CB);
            fmt(o + 3, first_le, T_INFO); // язык (bash, python...) остаётся видимым
            if !show { fmt(us, o + 3, T_HIDE); fmt(last_ls, ue, T_HIDE); }
            hdr_line(us, (first_le + 1).min(n));
            continue;
        }
        if let Some((tg, rw, rh)) = img_ref(&text, us, ue) && let Some(p) = img_find(&tg) && let Some((_, ih, _)) = img_load(&p, av, rw, rh) { // картинку рисует decorate в промежутке после строки; текст ссылки виден над ней при каретке
            if !show { fmt(us, ue, T_TINY); } // скрытая ссылка - строка в 1 пт, над картинкой пустого места нет
            para(us, ue1, 0.0, (ih + 6) as f32 * 72.0 / dpi);
            continue;
        }
        if is_rule(&text[us..ue]) { // линию рисует decorate; высоту задаёт первый символ (как у таблиц)
            tspan.push((us, ue)); // перестилизована: validate её не трогает
            if !show { fmt(us, ue, T_TINY); fmt(us, us + 1, T_ROW); }
            continue;
        }
        let hashes = (us..ue).take_while(|&i| text[i] == 35).count();
        let mut body = us;
        if (1..=6).contains(&hashes) && us + hashes < ue && text[us + hashes] == 32 {
            body = us + hashes + 1;
            fmt(body, ue, T_H + hashes - 1);
            if !show { fmt(us, body, T_HIDE); }
        }
        // Цитата "> текст": маркер скрыт вне курсора, текст курсивом приглушённым цветом. Чекбокс "- [x] текст": выполненный приглушается.
        if text[body..ue].starts_with(&[62, 32]) {
            if !show { fmt(body, body + 2, T_HIDE); }
            match callout(&text, us).filter(|_| body == us) {
                None => fmt(body + 2, ue, T_QUOTE),
                Some((k, true)) => { // "[!тип] заголовок": заголовок жирным цветом вида; без заголовка вместо него остаётся слово типа
                    fmt(body + 2, ue, T_CO + k);
                    if !show {
                        let j = (body + 2..ue).find(|&i| text[i] == 93).unwrap();
                        let titled = text[j + 1..ue].iter().any(|&c| c != 32);
                        fmt(body + 2, if titled { j + 1 } else { body + 4 }, T_HIDE);
                        if !titled { fmt(j, j + 1, T_HIDE); }
                    }
                }
                Some(_) => {}
            }
            body += 2;
        }
        else if let Some(m) = task_at(&text, body, ue) {
            if text[m + 3] != 32 { fmt(m + 6, ue, T_DONE); } // выполненный: приглушён и зачёркнут
            if !show { fmt(m, m + 2, T_HIDE); fmt(m + 2, m + 5, T_CBMARK); } // "- " скрыт, "[ ]" невидим (цвет фона), квадрат рисует decorate
            body = m + 6;
        }
        for m in [3, 2, 1] { inline(&text, body, ue, show, (96, m), T_CODE); } // `код`, ``код``, ```код```
        inline(&text, body, ue, show, (42, 3), T_BI); // ***жирный курсив***
        inline(&text, body, ue, show, (42, 2), T_BOLD); // **жирный**
        inline(&text, body, ue, show, (42, 1), T_ITALIC); // *курсив*
        inline(&text, body, ue, show, (126, 2), T_STRIKE); // ~~зачёркнутый~~
        inline(&text, body, ue, show, (61, 2), T_MARK); // ==выделение==
        links(&text, body, ue, show);
        for (a, e) in auto_urls(&text, body, ue) { fmt(a, e, T_LINK); }
        under(&text, body, ue, show);
        math(&text, body, ue, show);
        if let Some(m) = list_marker(&text, us, ue) { // висячий отступ по реальной ширине "- " / "1. " и интервал между пунктами
            para(us, ue1, (pos(m).0 - pos(us).0) as f32 * 72.0 / dpi, LIST_GAP);
        }
    }
    { // свёрнутые разделы скрываются после перекраски блоков (она сбрасывает формат); до освобождения диапазона RNG: fmt работает через него (без этого был вызов по нулевому указателю и вылет)
        let mut fl = FOLD.lock().unwrap();
        fl.retain(|&o| o < n && (o == 0 || text[o - 1] == 13) && head_level(&text, o) > 0);
        for &o in fl.iter() { if let Some((a, b)) = fold_range(&text, o) { fmt(a, b, T_HIDE); } }
    }
    c0(RNG.swap(0, Relaxed), 2);
    if let Some(b) = &tb { tb_free(rich, b); }
    if !same { *FENCES.lock().unwrap() = units(&lines_of(&text), &st).into_iter().filter(|u| u.2.is_some()).map(|u| (u.0, u.1)).collect(); }
    *prev = (text, lo, hi, st);
    drop(prev); // отпускаем до Unfreeze: перерисовка зовёт decorate, а он при занятом замке ничего не рисует
    send(EM_SETMODIFY, was_modified as usize, 0);
    // Смена шрифта/скрытие маркеров в строке с кареткой оставляет курсор нарисованным на старом месте (ввод при этом идёт верно).
    // Переустановка той же позиции обновляет отрисовку. Только для пустого выделения и не при полной перекраске (там каретка может быть вне экрана).
    // Не при клике по чекбоксу вдали от каретки: EXSETSEL прокручивает к ней, поэтому только если каретка видна.
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    let reset_caret = !full && !in_tbl && lo == hi && (0..rc[3]).contains(&pos(lo).1); // в таблице родная каретка скрыта: переустановка прокрутила бы к 1-пт тексту
    send(EM_SETEVENTMASK, 0, ENM_EVENTS);
    // Если RichEdit прокрутил к каретке из-за правок формата (каретка вне экрана), возвращаем верх ещё до Unfreeze: иначе первый кадр рисуется со сдвигом, а второй после возврата - это и было дёрганьем.
    let mut mid = [0i32; 2];
    send(EM_GETSCROLLPOS, 0, mid.as_mut_ptr() as isize);
    if !full && mid != top { send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize); }
    c1(DOC.load(Relaxed), 19, ptr(&mut frozen)); // Unfreeze
    // Перемещение выделения под Freeze "размораживает" RichEdit (промежуточный кадр = дёрганье при вводе), поэтому каретка переустанавливается после Unfreeze.
    // Перерисовка отложена до возврата в цикл сообщений, так что кадра между ними нет. IN_RESTYLE ещё держится: EN_SELCHANGE от этого вызова не запустит проход.
    if reset_caret { send(EM_EXSETSEL, 0, &s as *const [i32; 2] as isize); }
    // Страховка: если RichEdit прокрутил к каретке из-за наших правок формата, возвращаем верх на место. Прокрутка самого ввода уже случилась до нас.
    let mut now = [0i32; 2];
    send(EM_GETSCROLLPOS, 0, now.as_mut_ptr() as isize);
    if !full && now != top { send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize); }
    BLINK.store(true, Relaxed); // после правки каретка сразу видна
    // Оверлей рисуется только в области, которую перерисовал RichEdit, поэтому полная инвалидация (дёргала весь экран при каждой букве и клике) не нужна:
    // перерисовываем группу таблиц (ширины столбцов у всех строк общие) и строки старого/нового выделения (у них меняется показ разметки).
    // Формат строк рядом (маркеры списка) RichEdit при Unfreeze перерисовывает единым куском от верхней до нижней изменённой строки - вместе с таблицей между ними (кадр "очищено - нарисовано").
    // Если ничего не сдвинулось (высота документа та же) и строку таблицы мы не трогали, её пиксели на экране верны: снимаем с неё перерисовку.
    for (&(a, _), &y0) in trows.iter().zip(&ys) { // строка не менялась и не сдвинулась: пиксели на экране верны
        if tspan.iter().any(|t| t.0 == a) || pos(a).1 != y0 { continue; }
        let r = [0, y0, 32767, line_rect(a)[3]];
        if r[3] > y0 && y0 < rc[3] { unsafe { ValidateRect(rich, &r); } }
    }
    if full { unsafe { InvalidateRect(rich, null(), 0); } } else {
        // Отдельные прямоугольники: строки нового выделения, строки старого и каждая перестилизованная строка таблицы. Общая оболочка от старой каретки до новой
        // перерисовывала всё между ними (несколько строк таблицы или таблицу целиком при клике за её пределами).
        let rr = |a: usize, b: usize| [0, pos(a.min(n)).1, 32767, line_rect(b.min(n))[3]];
        let mut inv = vec![rr(lo, hi), rr(plo, phi)];
        for &(a, b) in &tspan { inv.push(rr(a, b)); }
        if moved { inv.push([0, (pos(lo.min(plo).min(n)).1 - 2).max(0), 32767, rc[3]]); }
        for r in inv { unsafe { InvalidateRect(rich, &r, 0); } }
    }
    undo_ctl(TOM_RESUME);
    LAST_LINES.store(lines_key(s), Relaxed);
    DIRTY.store(false, Relaxed);
    IN_RESTYLE.store(false, Relaxed);
}

// Вызывать при любом изменении текста/выделения. Пока зажата левая кнопка мыши (выделение), стилизацию откладываем до отпускания таймером.
// Каретка в строке таблицы живёт только между первой и последней вертикальной чертой: текст за последней чертой ломал строку (она переставала быть строкой таблицы).
fn clamp_row_caret() {
    let s = sel();
    if s[0] != s[1] || !in_table_row() { return; }
    let (t, c) = (get_editor_text(), s[0] as usize);
    let ps = pstart(&t, c);
    let row = &t[ps..eol(&t, ps)];
    let (Some(f), Some(l)) = (row.iter().position(|&x| x == 124), row.iter().rposition(|&x| x == 124)) else { return };
    if l > f && c > ps + l { set_sel(ps + l, ps + l); } else if c <= ps + f { set_sel(ps + f + 1, ps + f + 1); }
}
// В строке таблицы родную каретку RichEdit прячем: она стоит в скрытом 1-пт тексте, а настоящую рисует оверлей (две каретки мигали вместе).
static CARETOFF: AtomicBool = AtomicBool::new(false);
fn sync_caret() {
    let t = in_table_row();
    if CARETOFF.swap(t, Relaxed) != t { unsafe { if t { HideCaret(RICH.load(Relaxed)); } else { ShowCaret(RICH.load(Relaxed)); } } }
}
// Активная ячейка: строка и номер столбца. Перестилизация в таблице нужна только при смене ячейки или текста, а не при каждом уведомлении о выделении.
static CELLK: AtomicUsize = AtomicUsize::new(0);
fn cell_key() -> usize {
    let Ok(p) = PREV.try_lock() else { return 0 };
    let (t, c) = (&p.0, (sel()[0].max(0) as usize).min(p.0.len()));
    let ps = pstart(&t, c);
    if cells(t, ps, eol(t, ps)).is_none() { return 0; }
    ps * 64 + (ps..c).filter(|&i| is_pipe(t, i)).count().min(62) + 1
}
fn update() {
    if IN_RESTYLE.load(Relaxed) { return; }
    clamp_row_caret();
    sync_caret();
    if unsafe { GetKeyState(1) } < 0 { unsafe { SetTimer(MAIN.load(Relaxed), 1, 30, 0); } return; } // VK_LBUTTON = 1
    let (r, k) = (sel_range(), cell_key());
    let ranged = PREV.try_lock().is_ok_and(|p| (p.1, p.2) != r && (r.0 != r.1 || p.1 != p.2)); // выделение (в т.ч. найденное) в таблице красит decorate
    if DIRTY.load(Relaxed) || ranged || lines_key(sel()) != LAST_LINES.load(Relaxed) || CELLK.swap(k, Relaxed) != k { restyle(false); } // сдвиг каретки в другую ячейку меняет активную ячейку
}

// Рисование поверх RichEdit после его WM_PAINT: полоса слева у цитат и квадратик с галкой на месте "[ ]" у чекбоксов.
// Заливку и границы абзаца RichEdit не рисует (документация PARAFORMAT2: shading хранится, но не отображается), поэтому рисуем сами.
// Только видимые строки; строки с выделением показывают исходную разметку и не трогаются. Не проверено на Windows.
fn rect(dc: isize, x: i32, y: i32, wd: i32, h: i32, c: u32) {
    let b = unsafe { CreateSolidBrush(c) };
    unsafe { FillRect(dc, &[x, y, x + wd, y + h], b); DeleteObject(b); }
}
// Прямоугольник строки с символом i (клиентские координаты, ширина с запасом).
fn line_rect(i: usize) -> [i32; 4] { let y = pos(i).1; let nx = send(EM_LINEINDEX, send(EM_LINEFROMCHAR, i, 0) as usize + 1, 0); [0, y, 32767, if nx > 0 { pos(nx as usize).1 } else { y + 40 }] }
fn pos(i: usize) -> (i32, i32) { let mut p = [0i32; 2]; send(EM_POSFROMCHAR, p.as_mut_ptr() as usize, i as isize); (p[0], p[1]) }
// Таблицы: RichEdit не умеет ни сетку, ни выравнивание столбцов, ни жирный/ссылки в ячейках, поэтому рисуем сами поверх скрытых строк.
// Группа = подряд идущие строки таблицы. Столбцы вписываются в ширину окна (широкие сжимаются), текст ячейки переносится по словам, "<br>" - явный перенос.
// Высоту строки задаёт размер первого символа строки (restyle), decorate рисует по тем же расчётам: оба зовут table_fit.
type Grp = (Vec<(usize, usize, bool)>, Vec<i32>, Vec<usize>); // строки группы (начало, конец, разделитель?), ширины столбцов, число строк текста у каждой
struct Tb { dc: isize, px: i32, pad: i32, vpad: i32, fs: Vec<(u16, isize)>, grp: Option<Grp>, lo: usize, hi: usize, caret: Option<[i32; 4]> } // lo - каретка: её ячейка раскладывается по исходному тексту
fn tb_new(h: isize, lo: usize) -> Tb {
    let dpi = unsafe { GetDpiForWindow(h) }.max(96) as f32;
    Tb { dc: unsafe { GetDC(h) }, px: (base_pt() * dpi / 72.0).round() as i32, pad: (8.0 * dpi / 96.0) as i32, vpad: (TV_PAD * dpi / 72.0) as i32, fs: vec![], grp: None, lo, hi: lo, caret: None }
}
fn tb_free(h: isize, b: &Tb) { unsafe { ReleaseDC(h, b.dc); for f in &b.fs { DeleteObject(f.1); } } } // шрифты удаляем после ReleaseDC: пока выбраны в DC, удалить нельзя
fn avail(h: isize) -> i32 { let mut rc = [0i32; 4]; unsafe { GetClientRect(h, &mut rc); } (rc[2] - 14 - 12).max(200) } // 14 - левое поле, 12 - запас справа
fn tfont(b: &mut Tb, fl: u16) -> isize {
    if let Some(f) = b.fs.iter().find(|f| f.0 == fl) { return f.1; }
    let f = unsafe { CreateFontW(-(if fl & 96 != 0 { b.px * 7 / 10 } else { b.px }), 0, 0, 0, if fl & 1 != 0 { 700 } else { 400 }, ((fl >> 1) & 1) as u32, (((fl >> 3) | (fl >> 7)) & 1) as u32, ((fl >> 4) & 1) as u32, 1, 0, 0, 5, 0, w(if fl & 4 != 0 { CODE } else { UI }).as_ptr()) };
    b.fs.push((fl, f)); f
}
fn tsize(b: &mut Tb, fl: u16, s: &[u16]) -> [i32; 2] {
    let mut z = [0i32; 2];
    let f = tfont(b, fl);
    let _g = SelectObj::new(b.dc, f);
    unsafe { GetTextExtentPoint32W(b.dc, s.as_ptr(), s.len() as i32, &mut z); }
    z
}
fn table_group(t: &[u16], ps: usize) -> Vec<(usize, usize, bool)> {
    let row = |a: usize| { let e = eol(t, a); cells(t, a, e).map(|c| (a, e, is_sep(&c))) };
    let (mut v, mut a) = (vec![], ps);
    while let Some(r) = row(a) { v.push(r); if r.1 >= t.len() { break; } a = r.1 + 1; }
    a = ps;
    while a > 0 {
        let st = pstart(t, a - 1);
        let Some(r) = row(st) else { break };
        v.insert(0, r); a = st;
    }
    v
}
// Строки ячейки по "<br>" (также "<br/>", "<br />"): (начало строки, конец строки, конец тега); смещения в u16, как у текста документа.
fn br_split(c: &[u16]) -> Vec<(usize, usize, usize)> {
    let (mut v, mut st, mut i) = (vec![], 0, 0);
    while i + 3 <= c.len() {
        if c[i] == 60 && (c[i + 1] | 32) == 98 && (c[i + 2] | 32) == 114 { // "<br" без учёта регистра
            if let Some(e) = c[i..].iter().position(|&x| x == 62) { v.push((st, i, i + e + 1)); st = i + e + 1; i = st; continue; }
        }
        i += 1;
    }
    v.push((st, c.len(), c.len()));
    v
}
fn cell_lines(c: &[u16], hdr: bool) -> Vec<Vec<Run>> { br_split(c).into_iter().map(|(a, b, _)| runs(&c[a..b], hdr)).collect() }
// Номер ячейки под кареткой lo в строке таблицы [a,e): число "|" левее каретки минус первый.
fn act_cell(t: &[u16], a: usize, e: usize, lo: usize) -> Option<usize> {
    (!DSEL.load(Relaxed) && (a..=e).contains(&lo)).then(|| cell_of(t, a, e, lo))
}
// Номер ячейки строки [a,e) для позиции p: число "|" левее неё минус первый; правее последнего "|" - последняя ячейка.
fn cell_of(t: &[u16], a: usize, e: usize, p: usize) -> usize {
    let pipes = |to: usize| (a..to).filter(|&i| is_pipe(t, i)).count();
    pipes(p).saturating_sub(1).min(pipes(e).saturating_sub(2))
}
// Выделение, накрывающее несколько ячеек одной таблицы, - прямоугольник ячеек (как в Word), а не подряд идущий текст: иначе при протяжке в третьем столбце закрашивался и первый.
// Возвращает (строки от, до, столбцы от, до). Конец выделения в начале строки (тройной клик) относим к концу предыдущей.
fn sel_block(t: &[u16], rows: &[(usize, usize, bool)], lo: usize, hi: usize) -> Option<(usize, usize, usize, usize)> {
    if lo >= hi { return None; }
    let hi = if rows.iter().any(|r| r.0 == hi) { hi - 1 } else { hi };
    let f = |p: usize| { let j = rows.iter().position(|r| (r.0..=r.1).contains(&p))?; Some((j, if rows[j].2 { 0 } else { cell_of(t, rows[j].0, rows[j].1, p) })) };
    let ((r1, c1), (r2, c2)) = (f(lo)?, f(hi)?);
    ((r1, c1) != (r2, c2)).then(|| (r1.min(r2), r1.max(r2), c1.min(c2), c1.max(c2)))
}
// Исходный диапазон ячейки c (срез t) под кареткой lo: обрезанный по пробелам текст, расширенный до каретки (она может стоять среди пробелов у "|").
fn raw_range(t: &[u16], c: &[u16], lo: usize) -> (usize, usize) {
    let s = (c.as_ptr() as usize - t.as_ptr() as usize) / 2;
    let e = s + c.len();
    let l = lo.clamp((0..s).rev().find(|&i| is_pipe(t, i)).map_or(0, |i| i + 1), (e..t.len()).find(|&i| is_pipe(t, i)).unwrap_or(t.len()));
    (s.min(l), e.max(l))
}
// Активная ячейка показывает исходный текст (как строка с кареткой в обычном тексте), но "<br>" не виден: он только переносит строку.
// Возвращает (смещение начала строки экрана в тексте ячейки, её текст).
fn raw_lines(b: &mut Tb, c: &[u16], hdr: bool, inner: i32) -> Vec<(usize, Vec<u16>)> {
    let mut out = vec![];
    for (s, e, _) in br_split(c) {
        let mut off = s;
        for ln in wrap(b, &[(c[s..e].to_vec(), hdr as u16, None)], inner) {
            let txt: Vec<u16> = ln.into_iter().flat_map(|r| r.0).collect();
            let n = txt.len();
            out.push((off, txt));
            off += n;
        }
    }
    out
}
// Перенос прогонов по словам в ширину inner; слово длиннее строки режется по символам.
fn wrap(b: &mut Tb, rs: &[Run], inner: i32) -> Vec<Vec<Run>> {
    let (mut out, mut cur, mut x): (Vec<Vec<Run>>, Vec<Run>, i32) = (vec![], vec![], 0);
    for (txt, fl, url) in rs {
        let mut i = 0;
        while i < txt.len() {
            let e = txt[i..].iter().position(|&c| c == 32).map_or(txt.len(), |p| i + p + 1); // слово вместе с пробелом после него
            let mut word = &txt[i..e];
            i = e;
            while !word.is_empty() {
                let wd = tsize(b, *fl, word)[0];
                if x + wd <= inner { cur.push((word.to_vec(), *fl, url.clone())); x += wd; break; }
                if !cur.is_empty() { out.push(std::mem::take(&mut cur)); x = 0; continue; }
                let k = (1..=word.len()).take_while(|&k| tsize(b, *fl, &word[..k])[0] <= inner).count().max(1);
                cur.push((word[..k].to_vec(), *fl, url.clone()));
                out.push(std::mem::take(&mut cur));
                word = &word[k..];
            }
        }
    }
    if !cur.is_empty() || out.is_empty() { out.push(cur); }
    out
}
// Ширины столбцов: естественные, а если не влезают в avail - широкие сжимаются пропорционально, узкие остаются.
fn fit(ws: &mut [i32], avail: i32) {
    if ws.is_empty() || ws.iter().sum::<i32>() <= avail { return; }
    let share = avail / ws.len() as i32;
    let (big, small) = (ws.iter().filter(|&&x| x > share).sum::<i32>(), ws.iter().filter(|&&x| x <= share).sum::<i32>());
    for x in ws.iter_mut().filter(|x| **x > share) { *x = ((*x as i64 * (avail - small).max(avail / 2) as i64 / big as i64) as i32).max(share / 2); }
}
// Раскладка группы с абзацем ps (кэш в b.grp): ширины столбцов и число строк текста у каждой строки таблицы.
static TFIT: Mutex<Vec<(u64, Grp)>> = Mutex::new(Vec::new());
fn table_fit(b: &mut Tb, t: &[u16], ps: usize, av: i32) {
    if b.grp.as_ref().is_some_and(|g| g.0.iter().any(|r| r.0 == ps)) { return; }
    let rows = table_group(t, ps);
    // Раскладка (замеры текста GDI по каждому прогону каждой ячейки) считалась заново при каждом WM_PAINT, в том числе на каждой полоске при прокрутке: отсюда дёрганье, когда в кадр входит таблица.
    // Результат зависит только от текста группы, ширины, размера шрифта и ячейки с кареткой, поэтому помним последние раскладки (память - несколько чисел на таблицу).
    let (first, last) = (rows[0].0, rows[rows.len() - 1].1);
    let tkey = t[first..last.min(t.len())].iter().fold(first as u64 ^ (av as u64) << 20 ^ (b.px as u64) << 40 ^ DSEL.load(Relaxed) as u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100_0000_01B3)) ^ if (first..=last).contains(&b.lo) { (b.lo as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) } else { 0 };
    if let Some(g) = TFIT.lock().unwrap().iter().find(|g| g.0 == tkey) { b.grp = Some(g.1.clone()); return; }
    let parsed: Vec<Vec<Vec<Vec<Run>>>> = rows.iter().enumerate().map(|(k, &(a, e, sep))| if sep { vec![] } else { let h = rows.get(k + 1).is_some_and(|r| r.2); cells(t, a, e).unwrap().iter().map(|c| cell_lines(c, h)).collect() }).collect();
    let mut ws: Vec<i32> = vec![];
    for r in &parsed {
        for (i, c) in r.iter().enumerate() {
            let mut wd = 0;
            for l in c { let lw = l.iter().map(|x| tsize(b, x.1, &x.0)[0]).sum::<i32>(); wd = wd.max(lw); }
            wd += 2 * b.pad;
            if i < ws.len() { ws[i] = ws[i].max(wd); } else { ws.push(wd); }
        }
    }
    fit(&mut ws, av);
    let mut nl = vec![];
    for (k, (r, &(a, e, _))) in parsed.iter().zip(&rows).enumerate() {
        let (act, h, mut n) = (act_cell(t, a, e, b.lo), rows.get(k + 1).is_some_and(|r| r.2), 1);
        for (i, c) in r.iter().enumerate().take(ws.len()) {
            let inner = ws[i] - 2 * b.pad;
            let m = if act == Some(i) { let (s, en) = raw_range(t, cells(t, a, e).unwrap()[i], b.lo); raw_lines(b, &t[s..en], h, inner).len() } else { c.iter().map(|l| wrap(b, l, inner).len()).sum() };
            n = n.max(m);
        }
        nl.push(n);
    }
    b.grp = Some((rows, ws, nl));
    let mut c = TFIT.lock().unwrap();
    if c.len() >= 24 { c.remove(0); } // самые старые раскладки уходят
    c.push((tkey, b.grp.clone().unwrap()));
}
// X-смещение символа p внутри строки из прогонов (для подсветки)
fn run_x(b: &mut Tb, ln: &[Run], mut p: usize) -> i32 {
    let mut x = 0;
    for (txt, fl, _) in ln { if p <= txt.len() { return x + tsize(b, *fl, &txt[..p])[0]; } x += tsize(b, *fl, txt)[0]; p -= txt.len(); }
    x
}
fn row_draw(b: &mut Tb, m: isize, t: &[u16], ps: usize, x: i32, y: i32, rh: i32) {
    let (rows, ws, _) = b.grp.clone().unwrap();
    let k = rows.iter().position(|r| r.0 == ps).unwrap();
    let (a, e, sep) = rows[k];
    let hdr = !sep && rows.get(k + 1).is_some_and(|r| r.2);
    let total: i32 = ws.iter().sum();
    let line = th(4);
    rect(m, x, y, total, rh, if hdr || sep { th(2) } else { th(0) }); // заливка стирает прошлую отрисовку: текст поверх себя же даёт жирнее (полутона сглаживания копятся). Шапка включает тонкий разделитель: не рвётся
    if hdr || k == 0 { rect(m, x, y, total, 1, line); } // верх: у шапки и у первой строки таблицы без шапки
    if !hdr { rect(m, x, y + rh - 1, total, 1, line); } // низ шапки - нижняя линия разделителя
    let mut cx = x;
    for wd in &ws { rect(m, cx, y, 1, rh, line); cx += wd; }
    rect(m, cx - 1, y, 1, rh, line);
    if sep { return; }
    let (fh, ai, blk) = (tsize(b, 0, &[65, 103])[1], act_cell(t, a, e, b.lo), sel_block(t, &rows, b.lo, b.hi));
    unsafe { SetBkMode(m, 1); } // TRANSPARENT
    cx = x;
    for (i, c) in cells(t, a, e).unwrap().iter().enumerate().take(ws.len()) {
        let inner = ws[i] - 2 * b.pad;
        let lns: Vec<Vec<Run>> = if ai == Some(i) { // правка идёт на месте: исходный текст ячейки в её рамке, своя каретка
            let (s, en) = raw_range(t, c, b.lo);
            let raw = raw_lines(b, &t[s..en], hdr, inner);
            let rel = b.lo.clamp(s, en) - s;
            let j = raw.iter().rposition(|l| l.0 <= rel).unwrap_or(0);
            let kx = cx + b.pad + tsize(b, hdr as u16, &raw[j].1[..(rel - raw[j].0).min(raw[j].1.len())])[0];
            let ky = y + b.vpad + j as i32 * fh;
            b.caret = Some([kx, ky, kx + (b.pad / 4).max(1), ky + fh]);
            raw.into_iter().map(|l| vec![(l.1, hdr as u16, None)]).collect()
        } else { cell_lines(c, hdr).iter().flat_map(|l| wrap(b, l, inner)).collect() };
        // Выделение/найденное: ячейка целиком, если выделение накрывает её текст; иначе только вхождение выделенного текста (без учёта регистра), если оно найдено среди показанных строк
        let (cs, ce) = { let s0 = (c.as_ptr() as usize - t.as_ptr() as usize) / 2; (s0, s0 + c.len()) };
        let (mut whole, mut hl) = (false, vec![]);
        if let Some((r1, r2, c1, c2)) = blk { whole = (r1..=r2).contains(&k) && (c1..=c2).contains(&i); } else if b.lo < b.hi && b.lo < ce && b.hi > cs {
            let nd: Vec<u16> = t[b.lo.max(cs)..b.hi.min(ce)].iter().map(|&ch| fold(ch)).collect();
            if b.lo <= cs && b.hi >= ce { whole = true; } else {
                // Красим только то вхождение, которое выделено: k - номер выделенного среди одинаковых фрагментов исходного текста ячейки (раньше красились все совпадения).
                let rw: Vec<u16> = t[cs..ce].iter().map(|&ch| fold(ch)).collect();
                let st = b.lo.max(cs) - cs;
                let k = (0..st).filter(|&p| rw[p..].starts_with(&nd)).count();
                let mut seen = 0;
                for (li, ln) in lns.iter().enumerate() {
                    let tx: Vec<u16> = ln.iter().flat_map(|r| r.0.iter().map(|&ch| fold(ch))).collect();
                    for p in (0..=tx.len().saturating_sub(nd.len())).filter(|&p| tx[p..].starts_with(&nd)) {
                        if seen == k { hl.push((li, run_x(b, &ln, p), run_x(b, &ln, p + nd.len()))); }
                        seen += 1;
                    }
                }
                whole = hl.is_empty();
            }
        }
        let sc = mix(th(0), th(5), 45);
        if whole { rect(m, cx + 1, y + 1, ws[i] - 1, rh - 2, sc); }
        for (li, x1, x2) in hl { rect(m, cx + b.pad + x1, y + b.vpad + li as i32 * fh, x2 - x1, fh, sc); }
        let mut ty = y + b.vpad;
        for ln in lns {
            let mut tx = cx + b.pad;
            for (txt, fl, _) in ln {
                let wd = tsize(b, fl, &txt)[0];
                let ft = tfont(b, fl);
                if fl & 256 != 0 { rect(m, tx, ty, wd, fh, 0x3BEBFF); }
                let _g = SelectObj::new(m, ft); unsafe { SetTextColor(m, if fl & 256 != 0 { 0x202020 } else if fl & 4 != 0 { th(3) } else if fl & 8 != 0 { th(5) } else { th(1) }); TextOutW(m, tx, ty + if fl & 32 != 0 { fh * 3 / 10 } else { 0 }, txt.as_ptr(), txt.len() as i32); }
                tx += wd;
            }
            ty += fh;
        }
        cx += ws[i];
    }
    if let Some(c) = b.caret.filter(|c| c[1] >= y && c[3] <= y + rh && BLINK.load(Relaxed)) { rect(m, c[0], c[1], c[2] - c[0], c[3] - c[1], th(1)); } // своя каретка в той же буферной картинке
}
// Галка в квадрате со стороной side и левым верхним углом (bx, by).
fn tick(dc: isize, bx: i32, by: i32, side: i32, c: u32) {
    let u = (side / 6).max(1);
    for k in 0..(2 * u) { rect(dc, bx + u + k, by + side / 2 + k, 1, u + 1, c); }
    for k in 0..(4 * u) { rect(dc, bx + 3 * u + k, by + side / 2 + 2 * u - k, 1, u + 1, c); }
}
// Кнопка копирования в правом верхнем углу блока кода: квадрат от высоты первой строки (rest: она выше обычной, см. hdr_line); тот же расчёт в hit_at.
fn copy_rect(wd: i32, y: i32, lh: i32) -> [i32; 4] { let s = (lh - 6).clamp(12, 30); let (x, t) = (wd - 14 - s, y + (lh - s) / 2); [x, t, x + s, t + s] }
// Значок рисуется прямоугольниками, а не глифом шрифта: на 12 px глиф выходил грязным. Два листа или зелёная галка.
fn copy_btn(dc: isize, r: [i32; 4], done: bool) {
    let (s, bg) = (r[2] - r[0], mix(th(0), th(1), 8));
    let (ln, q) = (mix(th(0), th(1), 70), (r[2] - r[0]) * 6 / 10);
    rect(dc, r[0], r[1], s, s, mix(th(0), th(1), 30));
    rect(dc, r[0] + 1, r[1] + 1, s - 2, s - 2, bg);
    let (ix, iy) = (r[0] + (s - q) / 2, r[1] + (s - q) / 2);
    if done { return tick(dc, ix, iy, q, if DARK.load(Relaxed) { 0x48BB58 } else { 0x389848 }); }
    let sq = q * 7 / 10;
    for (o, fill) in [(0, false), (q - sq, true)] { // задний лист, затем передний со сдвигом
        if fill { rect(dc, ix + o, iy + o, sq, sq, bg); }
        for (rx, ry, rw, rh) in [(0, 0, sq, 1), (0, sq - 1, sq, 1), (0, 0, 1, sq), (sq - 1, 0, 1, sq)] { rect(dc, ix + o + rx, iy + o + ry, rw, rh, ln); }
    }
}
// Область кнопки блока с началом ps: перерисовывается только она (полная инвалидация дёргала бы весь экран).
fn copy_at(ps: usize) -> [i32; 4] {
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    let y = pos(ps).1;
    copy_rect(rc[2], y, line_rect(ps)[3] - y)
}
// Маркер списка по глубине, как в браузерах: диск, кружок, квадрат.
fn bullet(dc: isize, lvl: usize, cx: i32, cy: i32, d: i32, c: u32) {
    let r = d / 2;
    if lvl == 2 { rect(dc, cx - r, cy - r, d, d, c); return; }
    unsafe {
        let (pen, br) = (CreatePen(0, 1, c), if lvl == 1 { GetStockObject(5) } else { CreateSolidBrush(c) }); // 5 = NULL_BRUSH
        let (op, ob) = (SelectObject(dc, pen), SelectObject(dc, br));
        Ellipse(dc, cx - r, cy - r, cx + r + 1, cy + r + 1);
        SelectObject(dc, op); SelectObject(dc, ob);
        DeleteObject(pen);
        if lvl == 0 { DeleteObject(br); }
    }
}
// Сворачивание разделов: FOLD - начала абзацев-заголовков (сдвигаются вместе с правками). Раздел - от следующей строки до заголовка того же или более высокого уровня;
// скрывается тем же атрибутом, что и маркеры (скрытый абзац вместе со знаком конца схлопывается; на Windows не проверено). Файл не меняется. Заголовки внутри ``` не различаются.
static QUIET: AtomicBool = AtomicBool::new(false); // дерево перестраивается: смена выбора не открывает файлы
static FOLD: Mutex<Vec<usize>> = Mutex::new(Vec::new());
fn head_level(t: &[u16], ps: usize) -> usize { let h = t[ps.min(t.len())..].iter().take_while(|&&c| c == 35).count(); if (1..=6).contains(&h) && t.get(ps + h) == Some(&32) { h } else { 0 } }
fn fold_range(t: &[u16], ps: usize) -> Option<(usize, usize)> {
    let lv = head_level(t, ps);
    let a = eol(t, ps) + 1;
    if lv == 0 || a >= t.len() { return None; }
    let mut s = a;
    while s < t.len() { let h = head_level(t, s); if h > 0 && h <= lv { break; } s = eol(t, s) + 1; }
    Some((a, s.min(t.len())))
}
// Свёрнутые диапазоны и "видимое" начало строки: строка после свёрнутого раздела начинается для RichEdit в скрытом тексте, поэтому ps был бы абзацем из раздела
// (значок свёртки не рисовался, а заливка бралась от скрытой строки кода). Вложенные свёртки: берётся самый дальний конец.
fn fold_ranges(t: &[u16]) -> Vec<(usize, usize)> { FOLD.try_lock().map(|f| f.iter().filter_map(|&o| fold_range(t, o)).collect()).unwrap_or_default() }
fn vis_at(fr: &[(usize, usize)], t: &[u16], ci: usize) -> usize { fr.iter().filter(|r| (r.0..r.1).contains(&ci)).map(|r| r.1).max().map_or(ci, |e| e.min(t.len().saturating_sub(1))) }
fn toggle_fold(ps: usize) { { let mut f = FOLD.lock().unwrap(); if let Some(i) = f.iter().position(|&o| o == ps) { f.remove(i); } else { f.push(ps); } } restyle(true); }
fn m_at(t: &[u16], a: usize) -> usize { a + t[a..].iter().take_while(|&&c| c == 32).count() } // позиция маркера после пробелов отступа
// Задача "- [ ] ", в том числе вложенная (отступ из пробелов): позиция "-" или None. Общий разбор для стилизации, рисования и клика.
fn task_at(t: &[u16], a: usize, e: usize) -> Option<usize> { let m = m_at(t, a); (e >= m + 6 && t[m..m + 3] == [45, 32, 91] && t[m + 4..m + 6] == [93, 32] && matches!(t[m + 3], 32 | 120 | 88)).then_some(m) }
// Полупрозрачная заливка прямоугольника поверх уже нарисованного текста (AlphaBlend с точкой 1x1): текст остаётся видимым, фон окрашивается.
// m - общий DC с точкой 1x1 (создаётся один раз на проход decorate: создание DC и битмапа на каждую строку замедляло перерисовку).
fn tint(dc: isize, m: isize, r: [i32; 4], c: u32, a: u32) {
    if r[2] <= r[0] || r[3] <= r[1] { return; }
    rect(m, 0, 0, 1, 1, c);
    unsafe { AlphaBlend(dc, r[0], r[1], r[2] - r[0], r[3] - r[1], m, 0, 0, 1, 1, a << 16); } // BLENDFUNCTION: SourceConstantAlpha в третьем байте
}
// Высота строки таблицы в самом конце файла: следующей строки нет и измерить не по чему (прежние 20 px уводили нижнюю линию за край строки).
// Считаем так же, как restyle задаёт высоту: строки текста + поля; разделитель - тонкий (около 3 px при 96 dpi).
fn last_row_h(h: isize, b: &mut Tb, t: &[u16], ps: usize, av: i32) -> i32 {
    table_fit(b, t, ps, av); // раскладка из кэша, повторных замеров нет
    let Some((sep, n)) = b.grp.as_ref().and_then(|g| g.0.iter().position(|r| r.0 == ps).map(|k| (g.0[k].2, g.2[k] as i32))) else { return 20 };
    if sep { px(h, 3) } else { n * tsize(b, 0, &[65, 103])[1] + 2 * b.vpad }
}
fn decorate(h: isize, up: [i32; 4], rg: isize) { // up - область, которую только что перерисовал RichEdit: вне неё экран не трогаем
    let (Ok(prev), Ok(fences)) = (PREV.try_lock(), FENCES.try_lock()) else { return }; // идёт перестилизация: рисовать нечего
    let (t, lo, hi) = (&prev.0, prev.1, prev.2);
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(h, &mut rc); }
    let up = [up[0].max(0), up[1].max(0), up[2].min(rc[2]), up[3].min(rc[3])]; // буфер - только область обновления: мигание каретки и полоска прокрутки не копируют всё окно
    if up[2] <= up[0] || up[3] <= up[1] { return; }
    let (dl, dh) = if DSEL.load(Relaxed) { (DLO.load(Relaxed), DHI.load(Relaxed)) } else { (lo, hi) };
    let mut tb = tb_new(h, dl);
    tb.hi = dh; // выделение: ячейки таблицы красят его сами (текст строки скрыт)
    let (sdc, av) = (tb.dc, avail(h)); // оконный DC из tb_new - и источник, и приёмник
    // Двойная буферизация: копия экрана + наши фигуры собираются в памяти и уходят одним BitBlt: нет кадров "стёрли - дорисовали" (чекбоксы, таблицы).
    let (dc, tm, mem_bm, tbm) = unsafe { (CreateCompatibleDC(sdc), CreateCompatibleDC(sdc), CreateCompatibleBitmap(sdc, up[2] - up[0], up[3] - up[1]), CreateCompatibleBitmap(sdc, 1, 1)) };
    let (old_bm, old_tbm) = unsafe { (SelectObject(dc, mem_bm), SelectObject(tm, tbm)) };
    unsafe { SetViewportOrgEx(dc, -up[0], -up[1], null_mut()); BitBlt(dc, up[0], up[1], up[2] - up[0], up[3] - up[1], sdc, up[0], up[1], 0x00CC_0020); OffsetRgn(rg, -up[0], -up[1]); SelectClipRgn(dc, rg); } // рисуем в координатах клиента: начало буфера сдвинуто, регион клипа - в координатах устройства // клип по точной области обновления: между разрозненными областями заливка не копится
    tb.dc = dc;
    // Прокрутка двигает уже нарисованные пиксели вместе с оверлеем; прямоугольник своей каретки сдвигаем так же.
    let mut sp = [0i32; 2];
    send(EM_GETSCROLLPOS, 0, sp.as_mut_ptr() as isize);
    let dy = sp[1] - SCR.swap(sp[1], Relaxed);
    let old = { let mut c = CARET.lock().unwrap(); if dy != 0 && c[2] > c[0] { c[1] -= dy; c[3] -= dy; } *c };
    let mut line = (send(EM_GETFIRSTVISIBLELINE, 0, 0).max(0) as usize).saturating_sub(1); // на строку выше: строка ссылки может уйти за верх, а картинка под ней ещё видна
    let mut last = usize::MAX;
    let fr = fold_ranges(t);
    let mut btns = vec![];
    loop {
        let ci = send(EM_LINEINDEX, line, 0);
        if ci < 0 || ci as usize >= t.len() || ci as usize == last { break; }
        let ci = ci as usize;
        last = ci;
        let ci = vis_at(&fr, t, ci);
        let (x, y) = pos(ci);
        let nx = send(EM_LINEINDEX, line + 1, 0);
        let ps = pstart(t, ci);
        let pe = eol(t, ps);
        let here = READ.load(Relaxed) || lo <= pe && hi >= ps;
        let im = if ci == ps { img_ref(t, ps, pe).and_then(|(tg, rw, rh)| img_find(&tg).and_then(|p| img_load(&p, av, rw, rh))) } else { None };
        let lh0 = if nx > 0 { pos(nx as usize).1 - y } else if let Some(i) = &im { img_lh(h, here, i.1) } else if ci == ps && cells(t, ps, pe).is_some() { last_row_h(h, &mut tb, t, ps, av) } else { 20 };
        if lh0 <= 0 { line += 1; continue; } // строка скрыта (свёрнутый раздел)
        let lh = lh0.max(8);
        // Высота без добавленного интервала списка (он только под последней строкой пункта): маркер и чекбокс не съезжают вниз.
        let gl = if nx > 0 && nx as usize > pe && list_marker(t, ps, pe).is_some() { lh - ((LIST_GAP - 3.0) * unsafe { GetDpiForWindow(h) }.max(96) as f32 / 72.0) as i32 } else { lh };
        if y >= up[3].min(rc[3]) { break; }
        if y + lh <= up[1] { line += 1; continue; }
        let k = fences.partition_point(|f| f.0 <= ps);
        let code = k > 0 && fences[k - 1].1 >= ps; // внутри блока кода
        let row = if ci == ps && !code { cells(t, ps, pe) } else { None };
        // Заливка на всю строку, в том числе под кареткой, только внутри перерисованной области (иначе слои складываются): выноска - цветом вида, цитата - цветом полосы, блок кода - нейтральная
        let fill = if code { Some((th(4), 46)) } else if row.is_none() && t[ps..pe].starts_with(&[62, 32]) { Some(callout(t, ps).map_or((th(3), 34), |c| (co_color(c.0), if DARK.load(Relaxed) { 48 } else { 40 }))) } else { None };
        if ci == ps && !code && head_level(t, ps) > 0 { // значок сворачивания слева от заголовка: ▼ раскрыт, ▶ свёрнут
            let (cx, cy) = (x - 9, y + lh * 55 / 100);
            if FOLD.try_lock().is_ok_and(|f| f.contains(&ps)) { for k in 0..5 { rect(dc, cx - 2 + k, cy - 4 + k, 1, 9 - 2 * k, th(4)); } } else { for k in 0..5 { rect(dc, cx - 4 + k, cy - 2 + k, 9 - 2 * k, 1, th(4)); } }
        }
        if let Some((col, a)) = fill { tint(dc, tm, [(x - 9).max(up[0]), y.max(up[1]), (rc[2] - 8).min(up[2]), (y + lh).min(up[3])], col, a); }
        if code && ci == ps && fences[k - 1].0 == ps { btns.push((copy_rect(rc[2], y, lh), COPIED.load(Relaxed) == ps)); } // кнопка копирования рисуется после цикла: заливка следующей строки не ложится на неё
        if ci == ps && !code && row.is_none() && let Some((iw, ih, bm)) = im {
            let iy = y + (lh - ih - 3).max(0);
            unsafe { SelectObject(tm, bm); AlphaBlend(dc, x, iy, iw, ih, tm, 0, 0, iw, ih, 0x01FF_0000); SelectObject(tm, tbm); } // AC_SRC_ALPHA, прозрачность 255
        }
        if let Some(c) = row { // строки таблицы рисуются и при каретке в них (правка на месте); исключение - сырой разделитель
            if !(here && is_sep(&c)) { table_fit(&mut tb, t, ps, av); row_draw(&mut tb, dc, t, ps, x, y, if pe + 1 < t.len() { pos(pe + 1).1 - y } else { lh0 }); }
        } else if !here && !code {
            if ci == ps && is_rule(&t[ps..pe]) { rect(dc, x, y + lh / 2, rc[2] - x - 8, 1, th(4)); }
            else if t[ps..pe].starts_with(&[62, 32]) { rect(dc, x - 9, y, 3, lh, callout(t, ps).map_or(th(3), |c| co_color(c.0))); }
            else if ci == ps && let Some(mk) = task_at(t, ps, pe) {
                let ((x1, _), (x2, _)) = (pos(mk + 2), pos(mk + 5));
                let side = (x2 - x1).min(gl - 6).clamp(12, 16);
                let (bx, by) = (x1 + (x2 - x1 - side) / 2, y + (gl - side) / 2);
                rect(dc, x1, y, x2 - x1, gl, th(0));
                if t[mk + 3] == 32 { // пустой: рамка в 1 px
                    let bc = mix(th(1), th(0), if DARK.load(Relaxed) { 40 } else { 30 });
                    for (rx, ry, rw, rh) in [(bx, by, side, 1), (bx, by + side - 1, side, 1), (bx, by, 1, side), (bx + side - 1, by, 1, side)] { rect(dc, rx, ry, rw, rh, bc); }
                } else { // выполненный: зелёный квадрат и белая галка
                    rect(dc, bx, by, side, side, if DARK.load(Relaxed) { 0x48BB58 } else { 0x389848 });
                    tick(dc, bx, by, side, 0xFFFFFF);
                }
            } else if ci == ps && list_marker(t, ps, pe).is_some_and(|m| matches!(t[m - 2], 42 | 43)) { // "*" и "+" заменяем фигурой по глубине вложенности; "-" остаётся обычным тире
                let mk = m_at(t, ps);
                let (x1, x2) = (pos(mk).0, pos(mk + 1).0);
                rect(dc, x1, y, x2 - x1, gl, th(0));
                bullet(dc, (mk - ps).div_ceil(4) % 3, (x1 + x2) / 2, y + gl * 56 / 100, (tb.px * 3 / 10).max(4), th(1));
            }
        }
        line += 1;
    }
    for (r, done) in btns { copy_btn(dc, r, done); }
    if let Some(c) = tb.caret { *CARET.lock().unwrap() = c; } else if old[3] > up[1] && old[1] < up[3] { *CARET.lock().unwrap() = [0; 4]; } // строка с кареткой перерисована и каретки в ней уже нет
    unsafe {
        BitBlt(sdc, up[0], up[1], up[2] - up[0], up[3] - up[1], dc, up[0], up[1], 0x00CC_0020);
        SelectObject(tm, old_tbm); DeleteObject(tbm); DeleteDC(tm);
        SelectObject(dc, old_bm); DeleteObject(mem_bm); DeleteDC(dc);
    }
    tb.dc = sdc;
    tb_free(h, &tb);
}
// Буфер обмена. Копирование/вырезание отдаёт только текст выделения как есть (в нём уже Markdown: **, |, ```), без RTF: иначе в Word и мессенджеры
// уехали бы скрытые маркеры, шрифт 1 пт у таблиц и наши цвета. Вставка берёт только текст без чужого форматирования (оформит restyle).
// Форматы: CF_UNICODETEXT = 13, GMEM_MOVEABLE | GMEM_ZEROINIT = 0x42; память после SetClipboardData принадлежит системе.
fn clip_set(t: &[u16]) {
    unsafe {
        if OpenClipboard(MAIN.load(Relaxed)) == 0 { return; }
        EmptyClipboard();
        let h = GlobalAlloc(0x42, (t.len() + 1) * 2);
        let p = GlobalLock(h) as *mut u16;
        if !p.is_null() { std::ptr::copy_nonoverlapping(t.as_ptr(), p, t.len()); GlobalUnlock(h); SetClipboardData(13, h); }
        CloseClipboard();
    }
}
fn clip_raw(fmt: u32) -> Option<Vec<u8>> {
    unsafe {
        if OpenClipboard(MAIN.load(Relaxed)) == 0 { return None; }
        let h = GetClipboardData(fmt);
        let p = if h != 0 { GlobalLock(h) as *const u8 } else { null() };
        let r = (!p.is_null()).then(|| { let v = std::slice::from_raw_parts(p, GlobalSize(h)).to_vec(); GlobalUnlock(h); v });
        CloseClipboard();
        r
    }
}
fn clip_u16(fmt: u32) -> Option<String> { clip_raw(fmt).map(|b| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect::<Vec<_>>())) }
// "HTML Format": UTF-8 с заголовком; нужный кусок между комментариями-маркерами (смещения из заголовка не нужны).
fn clip_html() -> Option<String> {
    let b = clip_raw(unsafe { RegisterClipboardFormatW(w("HTML Format").as_ptr()) })?;
    let t = String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]).into_owned();
    t.get(t.find("<!--StartFragment-->")? + 20..t.find("<!--EndFragment-->")?).map(str::to_string)
}
fn copy_md() {
    let s = sel();
    let (lo, hi, t) = (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize, get_editor_text());
    if hi <= lo || lo >= t.len() { return; }
    clip_md(&t[lo..hi.min(t.len())]);
}
fn clip_md(t: &[u16]) { // в буфере Windows перевод строки \r\n
    let mut md = Vec::with_capacity(t.len());
    for &c in t { if c == 13 { md.extend([13, 10]); } else { md.push(c); } }
    clip_set(&md);
}
fn insert(md: &str) { send(EM_REPLACESEL, 1, w(&md.replace("\r\n", "\r").replace('\n', "\r")).as_ptr() as isize); } // 1 = можно отменить
// Вставка без сети: заголовок страницы берётся из самого буфера. Firefox кладёт "text/x-moz-url" (адрес, перевод строки, заголовок), Chrome/Edge при
// копировании ссылки - CF_HTML с <a href>. Иначе HTML -> Markdown, иначе обычный текст; голый адрес вставляется как есть.
fn paste() -> bool {
    let fs = clip_files();
    if !fs.is_empty() { let a = attach(&fs); if !a.is_empty() { insert(&a); return true; } } // файлы из Проводника: копия во вложения и ссылка (иначе RichEdit вставил бы картинку объектом)
    let text = clip_u16(13);
    let moz = clip_u16(unsafe { RegisterClipboardFormatW(w("text/x-moz-url").as_ptr()) }).and_then(|m| {
        let (u, t) = m.split_once('\n')?;
        let (u, t) = (u.trim(), t.trim().replace(['[', ']'], " "));
        (!t.is_empty() && t != u).then(|| format!("[{t}]({u})"))
    });
    let html = || clip_html().and_then(|h| html_to_md(&h)).map(|m| match m.strip_prefix('[').and_then(|r| r.strip_suffix(')')).and_then(|r| r.split_once("](")) { Some((a, b)) if a == b => a.to_string(), _ => m }); // [url](url) -> url
    let Some(md) = moz.or_else(html).or(text) else { return paste_image().is_some_and(|n| { insert(&format!("![[{n}]]")); true }) }; // только картинка: сохраняем и вставляем ссылку
    insert(&md);
    true
}

// HTML -> Markdown для вставки из браузера, чатов, Word. Событийный разбор без дерева. Текст без смысловых тегов (подсветка кода редакторов,
// простые div/span) не конвертируется: возвращается None и вставляется обычный текст, иначе схлопнулись бы отступы.
// Подписи языков над блоками кода в чатах и на сайтах (отдельной строкой "dockerfile", "json").
fn is_lang(s: &str) -> bool {
    "bash sh shell zsh powershell ps1 cmd bat python py javascript js typescript ts json yaml yml toml xml html css scss sql rust go c cpp c++ csharp c# java kotlin swift php ruby dockerfile docker ini markdown md text plaintext diff lua perl r makefile nginx graphql http console terminal vb jsx tsx".split(' ').any(|x| x == s)
}
fn entities(s: &str) -> String {
    let (mut o, mut r) = (String::with_capacity(s.len()), s);
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let end = r.find(';').filter(|&e| e <= 10);
        let c = end.and_then(|e| match &r[1..e] {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some(' '), "mdash" => Some('—'), "ndash" => Some('–'),
            "hellip" => Some('…'), "laquo" => Some('«'), "raquo" => Some('»'), "rarr" => Some('→'), "larr" => Some('←'), "copy" => Some('©'), "times" => Some('×'),
            n => n.strip_prefix('#').and_then(|d| match d.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok(), None => d.parse().ok() }).and_then(char::from_u32),
        });
        match (c, end) { (Some(c), Some(e)) => { o.push(if c == '\u{a0}' { ' ' } else { c }); r = &r[e + 1..]; } _ => { o.push('&'); r = &r[1..]; } }
    }
    o + r
}
// Ссылки из описаний YouTube идут через youtube.com/redirect: настоящий адрес лежит в параметре q=.
fn unredirect(h: &str) -> String {
    h.strip_prefix("https://www.youtube.com/redirect?").and_then(|a| a.split('&').find_map(|p| p.strip_prefix("q="))).map(pct_dec)
        .filter(|u| u.starts_with("http") && !u.contains(char::is_control)).unwrap_or_else(|| h.to_string())
}
enum Tok { Text(String), Open(String, Vec<(String, String)>), Close(String) }
fn tokens(h: &str) -> Vec<Tok> {
    let (b, mut v, mut i) = (h.as_bytes(), vec![], 0);
    let mut st: Vec<(String, Option<String>, bool)> = vec![]; // открытые теги: (имя, замена, переносы значимы). <div role="heading" aria-level="2"> (Google, чаты) = <h2>
    while i < b.len() {
        if b[i] != b'<' {
            let e = h[i..].find('<').map_or(b.len(), |x| i + x);
            let s = entities(&h[i..e]);
            i = e;
            if !st.last().is_some_and(|x| x.2) { v.push(Tok::Text(s)); continue; }
            for (k, l) in s.split('\n').enumerate() { // white-space: pre-wrap (описания YouTube, чаты): перенос в тексте виден как <br>
                if k > 0 { v.push(Tok::Open("br".into(), vec![])); }
                if !l.is_empty() { v.push(Tok::Text(l.into())); }
            }
            continue;
        }
        if h[i..].starts_with("<!--") { i = h[i..].find("-->").map_or(b.len(), |x| i + x + 3); continue; }
        let (mut e, mut q) = (i + 1, 0u8); // конец тега: первый '>' вне кавычек
        while e < b.len() && (b[e] != b'>' || q != 0) { if q == 0 && (b[e] == b'"' || b[e] == b'\'') { q = b[e]; } else if b[e] == q { q = 0; } e += 1; }
        let inner = &h[i + 1..e.min(b.len())];
        i = e + 1;
        if inner.starts_with(['!', '?']) { continue; }
        if let Some(c) = inner.strip_prefix('/') {
            let c = c.trim().to_lowercase();
            let rep = st.iter().rposition(|x| x.0 == c).and_then(|i| st.drain(i..).next().and_then(|x| x.1));
            v.push(Tok::Close(rep.unwrap_or(c)));
            continue;
        }
        let nend = inner.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(inner.len());
        let (mut rest, mut at) = (&inner[nend..], vec![]);
        loop {
            rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
            let ne = rest.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(rest.len());
            if ne == 0 { break; }
            let (k, r) = (rest[..ne].to_lowercase(), rest[ne..].trim_start());
            let Some(r) = r.strip_prefix('=') else { at.push((k, String::new())); rest = r; continue };
            let r = r.trim_start();
            let (val, r) = match r.chars().next() { Some(q @ ('"' | '\'')) => { let e = r[1..].find(q).map_or(r.len(), |x| x + 1); (&r[1..e], r.get(e + 1..).unwrap_or("")) } _ => { let e = r.find(char::is_whitespace).unwrap_or(r.len()); (&r[..e], &r[e..]) } };
            at.push((k, entities(val)));
            rest = r;
        }
        let name = inner[..nend].to_lowercase();
        let heading = at.iter().any(|x| x.0 == "role" && x.1 == "heading").then(|| format!("h{}", at.iter().find(|x| x.0 == "aria-level").and_then(|x| x.1.parse::<u8>().ok()).unwrap_or(2).clamp(1, 6)));
        if !(matches!(name.as_str(), "br" | "hr" | "img" | "input" | "meta" | "link" | "source" | "wbr") || inner.ends_with('/')) { // Свой white-space из style (Chrome вписывает его при копировании) или класса (Firefox стили не вписывает), иначе как у родителя.
            let own = at.iter().find(|x| x.0 == "style").and_then(|x| x.1.split(';').rev().find_map(|d| d.split_once(':').filter(|d| matches!(d.0.trim(), "white-space" | "white-space-collapse")).map(|d| { let v = d.1.trim(); v.starts_with("pre") || v == "break-spaces" })));
            let pre = own.unwrap_or_else(|| at.iter().any(|x| x.0 == "class" && x.1.contains("pre-wrap")) || st.last().is_some_and(|x| x.2));
            st.push((name.clone(), heading.clone(), pre));
        }
        v.push(Tok::Open(heading.unwrap_or(name), at));
    }
    v
}
#[derive(Default)]
struct Md { out: String, bq: usize, lists: Vec<(bool, usize)>, pre: bool, cell: bool, blank: bool, lead: bool, semantic: bool, lang_at: usize, opens: Vec<usize>, links: Vec<Option<String>>, saved: Vec<String>, row: Vec<String>, rows: Vec<Vec<String>>, skip: Option<(String, usize)>, mark: usize, math: Option<(bool, String)>, ann: bool }
impl Md {
    fn prefix(&self) -> String { if self.cell { String::new() } else { "> ".repeat(self.bq) + &"    ".repeat(self.lists.len().saturating_sub(1)) } }
    fn push(&mut self, s: &str) {
        if s.is_empty() { return; }
        // Строка внутри пункта списка (второй абзац, текст после вложенного списка) сдвигается под текст пункта; ограждения ``` остаются в колонке 0.
        // Блок кода всегда с колонки 0 (редактор узнаёт ограждение в начале строки; вложенный список сдвигал его на 4 пробела): только "> " цитаты.
        if self.out.is_empty() || self.out.ends_with('\n') { let p = if self.pre || s.starts_with("```") { "> ".repeat(if self.cell { 0 } else { self.bq }) } else { self.prefix() + if !self.lists.is_empty() && !self.cell { "   " } else { "" } }; self.out.push_str(&p); }
        self.out.push_str(s);
        self.blank = false;
    }
    // Сразу после маркера пункта перенос не нужен: <li><p>текст</p></li> (Google, DeepSeek) иначе давал "1." отдельной строкой, а текст под ним.
    fn nl(&mut self) { if self.out.len() != self.mark && !self.out.is_empty() && !self.out.ends_with('\n') { self.out.push('\n'); } }
    fn blank(&mut self) {
        self.nl();
        if !self.out.is_empty() && !self.blank && !self.cell { let p = self.prefix(); self.out.push_str(p.trim_end()); self.out.push('\n'); self.blank = true; }
    }
    fn text(&mut self, t: &str) {
        if self.pre { for l in t.split_inclusive('\n') { self.push(l); } return; }
        let core = t.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut s = if core.is_empty() { if t.is_empty() { String::new() } else { " ".into() } } else { format!("{}{core}{}", if t.starts_with(char::is_whitespace) { " " } else { "" }, if t.ends_with(char::is_whitespace) { " " } else { "" }) };
        if self.lead || self.out.is_empty() || self.out.ends_with([' ', '\n']) { s = s.trim_start().to_string(); }
        if !s.is_empty() { self.lead = false; self.push(&s); }
    }
    // Открывающий маркер встраиваемого элемента; закрывающий ставится перед хвостовыми пробелами (иначе "**текст **" не работает), пустой элемент удаляется.
    fn begin(&mut self, m: &str) { self.push(m); self.opens.push(self.out.len()); self.lead = true; }
    fn end(&mut self, open: &str, tail: &str) {
        let sp = self.out.len() - self.out.trim_end_matches(' ').len();
        let spaces = self.out.split_off(self.out.len() - sp);
        if self.opens.pop().is_some_and(|p| p == self.out.len()) { let l = self.out.len() - open.len(); self.out.truncate(l); } else { self.out.push_str(tail); }
        self.out.push_str(&spaces);
    }
    fn event(&mut self, t: Tok) {
        if let Some((n, d)) = &mut self.skip {
            match &t { Tok::Open(x, _) if x == n => *d += 1, Tok::Close(x) if x == n => { *d -= 1; if *d == 0 { self.skip = None; } } _ => {} }
            return;
        }
        // Формулы (KaTeX/MathJax/Gemini): берём TeX из <annotation encoding="application/x-tex"> внутри <math> и отдаём как \(..\) / \[..\]; остальной MathML - дубль видимой вёрстки, выкидываем.
        if let Some((disp, tex)) = &mut self.math {
            match &t {
                Tok::Text(s) if self.ann => tex.push_str(s),
                Tok::Open(n, a) if n == "annotation" && a.iter().any(|x| x.0 == "encoding" && x.1.contains("tex")) => self.ann = true,
                Tok::Open(n, _) if n == "br" && self.ann => tex.push(' '),
                Tok::Close(n) if n == "annotation" => self.ann = false,
                Tok::Close(n) if n == "math" => {
                    let (d, x) = (*disp, tex.trim().to_string());
                    self.math = None; self.ann = false;
                    if !x.is_empty() { self.semantic = true; self.push(&if d { format!("\\[{x}\\]") } else { format!("\\({x}\\)") }); }
                }
                _ => {}
            }
            return;
        }
        if let Tok::Open(n, a) = &t {
            if n == "math" { self.math = Some((a.iter().any(|x| x.0 == "display" && x.1 == "block"), String::new())); return; }
            // data-math / data-latex (Gemini и др.): TeX лежит в атрибуте, содержимое - вёрстка формулы
            if let Some(x) = a.iter().find(|x| (x.0 == "data-math" || x.0 == "data-latex") && !x.1.trim().is_empty()) {
                let d = a.iter().any(|y| y.0 == "class" && (y.1.contains("block") || y.1.contains("display")));
                self.semantic = true; self.push(&if d { format!("\\[{}\\]", x.1.trim()) } else { format!("\\({}\\)", x.1.trim()) });
                self.skip = Some((n.clone(), 1)); return;
            }
            if a.iter().any(|x| x.0 == "class" && x.1.split_whitespace().any(|c| c == "katex-html")) { self.skip = Some((n.clone(), 1)); return; } // визуальная копия формулы KaTeX
        }
        match t { Tok::Text(s) => self.text(&s), Tok::Open(n, a) => self.open(&n, &a), Tok::Close(n) => self.close(&n) }
    }
    fn open(&mut self, n: &str, a: &[(String, String)]) {
        let attr = |k: &str| a.iter().find(|x| x.0 == k).map(|x| x.1.as_str());
        if matches!(n, "script" | "style" | "svg" | "button" | "template" | "noscript" | "select" | "head") { self.skip = Some((n.to_string(), 1)); return; }
        if matches!(n, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "hr" | "ul" | "ol" | "a" | "img" | "pre" | "code" | "b" | "strong" | "i" | "em" | "del" | "s" | "u" | "blockquote" | "table") { self.semantic = true; }
        if self.pre { // внутри блока кода разметка не нужна: только переносы и язык
            match n { "br" => self.text("\n"), "div" | "p" => self.nl(), "code" => if let Some(l) = attr("class").and_then(|c| c.split_whitespace().find_map(|x| x.strip_prefix("language-").or(x.strip_prefix("lang-")))).filter(|_| self.out[..self.lang_at].ends_with("```")) { self.out.insert_str(self.lang_at, l); }, _ => {} }
            return;
        }
        match n {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => { self.blank(); self.push(&format!("{} ", "#".repeat((n.as_bytes()[1] - b'0') as usize))); self.lead = true; }
            "p" => if self.lists.is_empty() && !self.cell { self.blank() } else { self.nl() },
            "div" | "section" | "article" | "header" | "footer" | "main" | "aside" | "figure" | "figcaption" | "details" | "summary" | "nav" | "dl" | "dt" | "dd" => self.nl(),
            "br" => if self.cell { self.out.push('\n') } else { self.push("  \n") }, // в ячейке перенос позже станет "<br>"
            "hr" => { self.blank(); self.push("---"); self.blank(); }
            "ul" | "ol" => { if self.lists.is_empty() { self.blank() } else { self.nl() } self.lists.push((n == "ol" || attr("style").is_some_and(|s| s.contains("decimal")), attr("start").and_then(|s| s.parse().ok()).unwrap_or(1))); }
            "li" => {
                self.nl();
                let (ord, k) = self.lists.last().copied().unwrap_or((false, 1));
                let p = self.prefix();
                self.out.push_str(&format!("{p}{}", if ord { format!("{k}. ") } else { "* ".into() }));
                if let Some(l) = self.lists.last_mut() { l.1 += 1; }
                self.mark = self.out.len();
                self.blank = false; self.lead = true;
            }
            "input" => if attr("type") == Some("checkbox") { self.push(if attr("checked").is_some() { "[x] " } else { "[ ] " }); },
            "blockquote" => { self.blank(); self.bq += 1; }
            "pre" => {
                // Подпись языка отдельной строкой перед блоком (чаты: "json" над кодом) уходит в ограждение ```json.
                let ui = |w: &str| matches!(w.to_lowercase().as_str(), "copy" | "copied" | "download" | "run" | "edit" | "копировать" | "скопировано" | "скопировать" | "скачать" | "запустить" | "редактировать"); // подписи кнопок шапки блока кода
                loop {
                    let t = self.out.trim_end();
                    let ls = t.rfind('\n').map_or(0, |i| i + 1);
                    let ws: Vec<&str> = t[ls..].split_whitespace().collect();
                    let k = ws.iter().take_while(|w| !ui(w)).count();
                    if k == ws.len() { break; }
                    let kept = ws[..k].join(" ");
                    self.out.truncate(ls); self.out.push_str(&kept);
                    if k > 0 { break; }
                }
                let t = self.out.trim_end();
                let ls = t.rfind('\n').map_or(0, |i| i + 1);
                let l = t[ls..].trim_start(); // подпись языка внутри пункта списка идёт с отступом
                let label = if is_lang(l) || ((ls == 0 || t[..ls].ends_with("\n\n")) && !l.is_empty() && l.len() <= 20 && l.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+#-._".contains(c))) { l.to_string() } else { String::new() };
                if !label.is_empty() { self.out.truncate(ls); self.blank = true; }
                self.blank();
                self.push("```");
                self.out.push_str(&label);
                self.lang_at = self.out.len();
                self.out.push('\n');
                self.pre = true;
            }
            "b" | "strong" => self.begin("**"), "i" | "em" => self.begin("*"), "del" | "s" | "strike" => self.begin("~~"), "u" => self.begin("<u>"), "code" | "kbd" => self.begin("`"),
            "a" => {
                let h = attr("href").filter(|h| !h.starts_with('#') && !h.to_lowercase().starts_with("javascript:")).map(|h| unredirect(h).replace(' ', "%20").replace('(', "%28").replace(')', "%29"));
                if h.is_some() { self.begin("["); }
                self.links.push(h);
            }
            "img" => if let Some(src) = attr("src").filter(|s| !s.is_empty() && !s.starts_with("data:") && !s.contains("favicon")) { self.push(&format!("![{}]({src})", attr("alt").unwrap_or(""))); },
            "table" => { self.blank(); self.rows.clear(); }
            "tr" => self.row.clear(),
            "td" | "th" => { self.saved.push(std::mem::take(&mut self.out)); self.cell = true; self.lead = true; }
            _ => {}
        }
    }
    fn close(&mut self, n: &str) {
        if self.pre {
            if n == "pre" {
                // подпись языка первой строкой внутри <pre> тоже уходит в ограждение
                let body = &self.out[self.lang_at + 1..];
                if let Some(i) = body.find('\n').filter(|_| self.out[..self.lang_at].ends_with("```")) {
                    let l = body[..i].trim().to_string();
                    if is_lang(&l) && !body[i..].trim().is_empty() { self.out.replace_range(self.lang_at + 1..self.lang_at + 2 + i, ""); self.out.insert_str(self.lang_at, &l); }
                }
                while self.out.ends_with("\n\n") { self.out.pop(); } self.nl(); self.push("```"); self.pre = false; self.blank(); } else if n == "div" || n == "p" { self.nl(); } return; }
        match n {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self.blank(),
            "p" => if self.lists.is_empty() && !self.cell { self.blank() } else { self.nl() },
            "div" | "section" | "article" | "header" | "footer" | "main" | "aside" | "figure" | "figcaption" | "details" | "summary" | "nav" | "dl" | "dt" | "dd" | "li" => self.nl(),
            "ul" | "ol" => { self.lists.pop(); if self.lists.is_empty() { self.blank() } else { self.nl() } }
            "blockquote" => { self.bq = self.bq.saturating_sub(1); self.blank = false; self.blank(); } // пустая строка уже вне цитаты: иначе следующий абзац прилип бы к ней
            "b" | "strong" => self.end("**", "**"), "i" | "em" => self.end("*", "*"), "del" | "s" | "strike" => self.end("~~", "~~"), "u" => self.end("<u>", "</u>"), "code" | "kbd" => self.end("`", "`"),
            "a" => if let Some(Some(h)) = self.links.pop() { self.end("[", &format!("]({h})")); },
            "td" | "th" => if let Some(o) = self.saved.pop() {
                let c = std::mem::replace(&mut self.out, o);
                self.cell = !self.saved.is_empty();
                self.row.push(c.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("<br>").replace('|', "\\|"));
            },
            "tr" => { let r = std::mem::take(&mut self.row); self.rows.push(r); }
            "table" => {
                let rows = std::mem::take(&mut self.rows);
                let n = rows.iter().map(|r| r.len()).max().unwrap_or(0);
                for (i, r) in rows.iter().enumerate() {
                    let line = format!("| {} |", (0..n).map(|c| r.get(c).map_or("", |s| s.as_str())).collect::<Vec<_>>().join(" | "));
                    self.push(&line); self.out.push('\n');
                    if i == 0 { self.push(&format!("|{}|", vec![" --- "; n].join("|"))); self.out.push('\n'); }
                }
                self.blank();
            }
            _ => {}
        }
    }
}
// Мышиное выделение в чате: ответ лежит внутри пункта "2." без текста и с пустым "####"; убираем маркер и отступ в 3 пробела.
fn chat_unwrap(s: &str) -> String {
    let ls: Vec<&str> = s.split('\n').collect();
    let Some(i) = ls.iter().position(|l| { let l = l.trim_end(); l.len() > 1 && l.ends_with('.') && l[..l.len() - 1].bytes().all(|b| b.is_ascii_digit()) }) else { return s.to_string() };
    let rest = ls[i + 1..].iter().filter(|l| l.trim() != "####").map(|l| l.strip_prefix("   ").unwrap_or(l));
    ls[..i].iter().copied().chain(rest).collect::<Vec<_>>().join("\n")
}
fn html_to_md(h: &str) -> Option<String> {
    let mut m = Md::default();
    for t in tokens(h) { m.event(t); }
    let s = chat_unwrap(m.out.trim());
    (m.semantic && !s.is_empty()).then_some(s)
}

// Ctrl+клик по ссылке открывает её в браузере (обычный клик ставит каретку: случайно ничего не запускается). Только http/https:
// ShellExecute запустил бы и file:, и .exe из текста заметки. Вики-ссылки ждут дерева файлов. Использует снимок PREV, он синхронен с экраном.
fn open_url(u: &str) -> bool {
    let u = if u.starts_with("www.") { format!("https://{u}") } else { u.to_string() };
    let ok = u.starts_with("http://") || u.starts_with("https://");
    if ok { unsafe { ShellExecuteW(0, w("open").as_ptr(), w(&u).as_ptr(), null(), null(), 1); } } // SW_SHOWNORMAL
    ok
}
// Чекбокс: точечная правка без перестилизации и Freeze: один символ меняется через TOM, перекрашивается только текст пункта, символ в снимке PREV подменяется сразу
// (поэтому события выключены: EN_CHANGE-проход не нужен, а замок PREV занят). Дальше перерисовывается одна строка: decorate рисует квадрат в буфере. История Ctrl+Z не засоряется.
fn toggle(i: usize) -> bool {
    let Ok(mut prev) = PREV.try_lock() else { return false };
    let Some(&c) = prev.0.get(i).filter(|&&c| matches!(c, 32 | 120 | 88)) else { return false };
    let new_c = if c == 32 { 120u16 } else { 32 };
    let ps = pstart(&prev.0, i);
    let pe = eol(&prev.0, ps);
    let m = m_at(&prev.0, ps);
    if m + 5 > pe { return false; }
    let ts = (m + 6).min(pe);
    send(EM_SETEVENTMASK, 0, 0);
    undo_ctl(TOM_SUSPEND);
    let r = new_range();
    c2(r, 28, i as isize, i as isize + 1);
    c1(r, 10, new_c as isize); // SetChar
    c0(r, 2);
    RNG.store(new_range(), Relaxed);
    if new_c == 120 { fmt(ts, pe, T_DONE); } else { // shortcut: <u> и формулы в строке перекрасятся при следующей перестилизации, при заметной разнице добавить under/math
        fmt(ts, pe, T_BASE);
        let show = READ.load(Relaxed);
        for ml in [3, 2, 1] { inline(&prev.0, ts, pe, show, (96, ml), T_CODE); }
        inline(&prev.0, ts, pe, show, (42, 3), T_BI);
        inline(&prev.0, ts, pe, show, (42, 2), T_BOLD);
        inline(&prev.0, ts, pe, show, (42, 1), T_ITALIC);
        inline(&prev.0, ts, pe, show, (126, 2), T_STRIKE);
        inline(&prev.0, ts, pe, show, (61, 2), T_MARK);
        links(&prev.0, ts, pe, show);
        for (a, e) in auto_urls(&prev.0, ts, pe) { fmt(a, e, T_LINK); }
    }
    c0(RNG.swap(0, Relaxed), 2);
    undo_ctl(TOM_RESUME);
    send(EM_SETEVENTMASK, 0, ENM_EVENTS);
    prev.0[i] = new_c;
    drop(prev);
    unsafe { SetTimer(MAIN.load(Relaxed), 5, 1000, 0); InvalidateRect(RICH.load(Relaxed), &line_rect(ps), 0); } // 5 - автосохранение
    true
}
// Backspace/Delete рядом с "<br>" удаляет тег целиком: иначе от него остаётся видимый обломок "<br".
fn del_br(back: bool) -> bool {
    let s = sel();
    if s[0] != s[1] { return false; }
    let c = s[0] as usize;
    let r = PREV.try_lock().ok().and_then(|p| {
        let t = &p.0;
        let (a, b) = if back { (t.get(..c)?.iter().rposition(|&x| x == 60 || x == 13)?, c) } else { (c, c + t.get(c..)?.iter().position(|&x| x == 62 || x == 13)? + 1) };
        let g = t.get(a..b)?;
        (g.len() > 3 && g[0] == 60 && (g[1] | 32) == 98 && (g[2] | 32) == 114 && g[3..g.len() - 1].iter().all(|&x| x != 62) && g[g.len() - 1] == 62).then_some([a as i32, b as i32])
    }); // замок отпущен до правки: она вызовет перестилизацию
    r.is_some_and(|r| { send(EM_EXSETSEL, 0, &r as *const [i32; 2] as isize); insert(""); true })
}
// Клик в строку таблицы (r - левый верх строки): ссылка в ячейке открывается, иначе каретка встаёт в исходный текст ячейки под курсором.
// Раскладка та же, что при рисовании. Прямоугольники ссылок не хранятся: после прокрутки они устаревали бы, а оверлей перерисовывается частично.
fn cell_hit(h: isize, ps: usize, p: [i32; 2], r: [i32; 2], lk: bool) -> Option<Result<(i32, usize, usize), String>> { // Ok((позиция каретки, начало и конец текста ячейки)) или адрес ссылки
    PREV.try_lock().ok().and_then(|prev| {
        let (t, e) = (&prev.0, eol(&prev.0, ps));
        let mut b = tb_new(h, usize::MAX);
        let o = (|| {
            table_fit(&mut b, t, ps, avail(h));
            let ws = b.grp.as_ref()?.1.clone();
            if p[0] >= r[0] + ws.iter().sum::<i32>() { return None; } // правее таблицы
            let (mut x, mut i) = (r[0], 0);
            while i + 1 < ws.len() && p[0] >= x + ws[i] { x += ws[i]; i += 1; }
            let hdr = b.grp.as_ref()?.0.iter().position(|g| g.0 == ps).and_then(|k| b.grp.as_ref()?.0.get(k + 1)).is_some_and(|g| g.2);
            let c = *cells(t, ps, e)?.get(i)?;
            let s0 = (c.as_ptr() as usize - t.as_ptr() as usize) / 2;
            let (s, en) = raw_range(t, c, s0);
            let inner = ws[i] - 2 * b.pad;
            let fh = tsize(&mut b, 0, &[65, 103])[1];
            let li = ((p[1] - r[1] - b.vpad) / fh).max(0) as usize;
            let lo = (sel()[0].max(0) as usize).min(t.len());
            if lk && !((ps..=e).contains(&lo) && act_cell(t, ps, e, lo) == Some(i)) { // в активной ячейке показан исходный текст: ссылок там нет
                let lns: Vec<Vec<Run>> = cell_lines(c, hdr).iter().flat_map(|l| wrap(&mut b, l, inner)).collect();
                let mut tx = x + b.pad;
                for (txt, fl, url) in lns.get(li).into_iter().flatten() {
                    let wd = tsize(&mut b, *fl, txt)[0];
                    if let Some(u) = url.as_ref().filter(|_| p[0] >= tx && p[0] < tx + wd) { return Some(Err(u.clone())); }
                    tx += wd;
                }
            }
            let ls = raw_lines(&mut b, &t[s..en], hdr, inner);
            let (off, txt) = &ls[li.min(ls.len() - 1)];
            let dx = p[0] - x - b.pad;
            let mut k = (0..=txt.len()).rev().find(|&k| tsize(&mut b, hdr as u16, &txt[..k])[0] <= dx).unwrap_or(0);
            if k < txt.len() && dx - tsize(&mut b, hdr as u16, &txt[..k])[0] > tsize(&mut b, hdr as u16, &txt[..k + 1])[0] - dx { k += 1; } // ближайшая граница символа
            Some(Ok(((s + off + k) as i32, s, en)))
        })();
        tb_free(h, &b);
        o
    })
}
fn cell_click(h: isize, ps: usize, p: [i32; 2], r: [i32; 2]) -> bool {
    match cell_hit(h, ps, p, r, false) { Some(Ok((o, ..))) => { send(EM_EXSETSEL, 0, &[o, o] as *const [i32; 2] as isize); true } _ => false }
}
// Строка таблицы под точкой клиентских координат (начало абзаца) и позиция символа под ней.
fn row_at(h: isize, p: [i32; 2]) -> (usize, Option<usize>) {
    let ci = unsafe { SendMessageW(h, EM_CHARFROMPOS, 0, [p[0], p[1]].as_ptr() as isize) }.max(0) as usize;
    let ps = PREV.try_lock().ok().and_then(|pr| { let t = &pr.0; let ps = pstart(t, ci); cells(t, ps, eol(t, ps)).filter(|_| !in_code(ps)).map(|_| ps) });
    (ci, ps)
}
// Выделение мышью в таблице: клик ставит каретку в ячейку, протяжка тянет выделение от неё по исходному тексту (скрытые строки RichEdit сам по мыши не выделит), двойной щелчок выделяет текст ячейки.
static DANCH: AtomicI32 = AtomicI32::new(-1);
static DSEL: AtomicBool = AtomicBool::new(false); static DLO: AtomicUsize = AtomicUsize::new(0); static DHI: AtomicUsize = AtomicUsize::new(0);
// Протяжка в таблице: перестилизация на каждое движение мыши дёргала всю таблицу. Пока кнопка зажата, считаем выделение только для decorate (без активной ячейки: высоты строк
// не меняются) и перерисовываем затронутые строки; настоящая перестилизация - один раз после отпускания (DIRTY).
fn drag_sel() {
    let s = sel();
    let (lo, hi) = (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize);
    let (olo, ohi) = if DSEL.swap(true, Relaxed) { (DLO.load(Relaxed), DHI.load(Relaxed)) } else { PREV.try_lock().map_or((lo, hi), |p| (p.1, p.2)) };
    DLO.store(lo, Relaxed); DHI.store(hi, Relaxed);
    let r = [0, pos(lo.min(olo)).1, 32767, line_rect(hi.max(ohi))[3]];
    unsafe { InvalidateRect(RICH.load(Relaxed), &r, 0); }
}
fn table_mouse(h: isize, m: u32, wp: usize, lp: isize) -> bool {
    let p = xy(lp);
    let (ci, row) = row_at(h, p);
    let hit = || row.and_then(|ps| { let (x, y) = pos(ps); cell_hit(h, ps, p, [x, y], false) });
    match m {
        0x200 if DANCH.load(Relaxed) >= 0 => { // WM_MOUSEMOVE
            if wp & 1 == 0 { DANCH.store(-1, Relaxed); return false; }
            let to = match hit() { Some(Ok((o, ..))) => o as usize, _ => ci };
            let a = DANCH.load(Relaxed);
            if sel() != [a, to as i32] { set_sel(a as usize, to); drag_sel(); }
            true
        }
        0x202 if DANCH.swap(-1, Relaxed) >= 0 => { unsafe { ReleaseCapture(); } if DSEL.swap(false, Relaxed) { DIRTY.store(true, Relaxed); update(); } true } // WM_LBUTTONUP
        0x203 => match hit() { Some(Ok((_, s, e))) => { set_sel(s, e); true } _ => false }, // WM_LBUTTONDBLCLK
        _ => false,
    }
}
// Enter в строке списка ("-", "*", "+", "- [ ]", "1."): новая строка с тем же маркером (у задачи пустой квадрат, у нумерации следующий номер); Enter на пустом пункте убирает маркер.
// Возвращает false, если это не список или каретка внутри маркера/есть выделение - тогда Enter работает как обычно.
fn list_enter() -> bool {
    let (t, s) = (get_editor_text(), sel());
    let c = s[0].max(0) as usize;
    if s[0] != s[1] || c > t.len() { return false; }
    let ps = pstart(&t, c);
    let pe = eol(&t, ps);
    let Some(m) = list_marker(&t, ps, pe).filter(|&m| c >= m) else { return false };
    if t[m..pe].iter().all(|&x| x == 32) { set_sel(ps, pe); insert(""); return true; }
    let mut p = String::from_utf16_lossy(&t[ps..m]);
    if let Some(i) = p.find("[x]").or_else(|| p.find("[X]")) { p.replace_range(i..i + 3, "[ ]"); }
    if let Some(d) = p.trim_start().find(|ch: char| !ch.is_ascii_digit()).filter(|&d| d > 0) {
        let ind = p.len() - p.trim_start().len();
        if let Ok(n) = p[ind..ind + d].parse::<u64>() { p.replace_range(ind..ind + d, &(n + 1).to_string()); }
    }
    insert(&format!("\n{p}"));
    true
}
// Кнопка "Таблица": 2 столбца, пустая шапка и одна строка; каретка в первой ячейке шапки. Если каретка не в начале строки, таблица начинается с новой строки.
fn new_table() {
    let (t, c) = (get_editor_text(), sel()[0].max(0) as usize);
    let c = c.min(t.len());
    let at_start = c == 0 || t[c - 1] == 13;
    insert(&format!("{}|  |  |\n| --- | --- |\n|  |  |\n", if at_start { "" } else { "\n" }));
    set_sel(c + (!at_start) as usize + 2, c + (!at_start) as usize + 2);
}
// Кнопка списка задач: на выделенных строках ставит или снимает "- [ ] ".
fn checklist() {
    let (t, r) = (get_editor_text(), sel());
    let ps = pstart(&t, r[0].max(0) as usize);
    let pe = eol(&t, (r[1].max(0) as usize).max(ps).min(t.len()));
    let o = String::from_utf16_lossy(&t[ps..pe]);
    let n = o.split('\r').map(|l| {
        let body = l.trim_start_matches(' ');
        let (ind, bare) = (&l[..l.len() - body.len()], ["- ", "* ", "+ "].iter().find_map(|p| body.strip_prefix(p)));
        match bare.and_then(|b| ["[ ] ", "[x] ", "[X] "].iter().find_map(|p| b.strip_prefix(p))) { Some(r) => format!("{ind}{r}"), None => format!("{ind}- [ ] {}", bare.unwrap_or(body)) } // маркер "- " заменяется, а не удваивается
    }).collect::<Vec<_>>().join("\n");
    set_sel(ps, pe); insert(&n); set_sel(ps, ps + n.encode_utf16().count());
}
// Абзац внутри блока ```: там "| a |" - обычный код.
fn in_code(ps: usize) -> bool { FENCES.try_lock().is_ok_and(|f| f.iter().any(|b| (b.0..=b.1).contains(&ps))) }
fn in_table_row() -> bool {
    let Ok(p) = PREV.try_lock() else { return false };
    let c = (sel()[0].max(0) as usize).min(p.0.len());
    let ps = pstart(&p.0, c);
    !in_code(ps) && cells(&p.0, ps, eol(&p.0, ps)).is_some()
}
// Структура таблицы: группа строк заменяется одним EM_REPLACESEL (один шаг Ctrl+Z, одна перестилизация). col: добавить колонку (иначе строку ниже строки с кареткой;
// из шапки - ниже разделителя). Каретка после правки встаёт в новую пустую ячейку.
// Правка таблицы целиком: группа разбирается в матрицу ячеек и выравнивается до числа колонок шапки (короткие строки, "||" и лишние ячейки - из-за них в части
// колонок нельзя было писать), правится и пишется обратно одной заменой (один шаг отмены).
fn table_edit(col: bool, del: bool) -> bool {
    let o = PREV.try_lock().ok().and_then(|p| {
        let (t, c) = (&p.0, (sel()[0].max(0) as usize).min(p.0.len()));
        let ps = pstart(&t, c);
        let g = table_group(t, ps);
        let k = g.iter().position(|r| r.0 == ps)?;
        let mut m: Vec<Vec<String>> = g.iter().map(|&(a, e, _)| cells(t, a, e).unwrap().iter().map(|x| String::from_utf16_lossy(x)).collect()).collect();
        let n = m[0].len();
        let i = act_cell(t, ps, g[k].1, c)?.min(n - 1);
        for (r, row) in m.iter_mut().enumerate() { row.resize(n, if g[r].2 { "---".into() } else { String::new() }); }
        let hdr = g.get(k + 1).is_some_and(|r| r.2);
        let (mut kr, mut ci) = (k, i);
        match (col, del) {
            (false, false) => { kr = if hdr { k + 2 } else { k + 1 }; m.insert(kr, vec![String::new(); n]); ci = 0; }
            (true, false) => { for (r, row) in m.iter_mut().enumerate() { row.push(if g[r].2 { "---".into() } else { String::new() }); } ci = n; }
            (false, true) => { if g[k].2 || hdr { return None; } m.remove(k); kr = k.min(m.len() - 1); } // шапку и разделитель удалять нельзя
            (true, true) => { if n < 2 { return None; } for row in &mut m { row.remove(i); } ci = i.min(n - 2); }
        }
        let (mut out, mut caret) = (String::new(), 0);
        for (r, row) in m.iter().enumerate() {
            if r > 0 { out.push('\r'); }
            out.push('|');
            for (j, x) in row.iter().enumerate() {
                if r == kr && j == ci { caret = g[0].0 + out.encode_utf16().count() + 1; }
                if x.is_empty() { out += " |"; } else { out += &format!(" {x} |"); }
            }
        }
        Some((g[0].0, g.last()?.1, out, caret))
    });
    o.is_some_and(|(s, e, txt, c)| {
        send(EM_EXSETSEL, 0, [s as i32, e as i32].as_ptr() as isize);
        insert(&txt);
        send(EM_EXSETSEL, 0, [c as i32, c as i32].as_ptr() as isize);
        true
    })
}
// Enter в ячейке: каретка в ту же колонку следующей строки (разделитель пропускается), в последней строке - новая строка. Как в Obsidian/Zettlr.
fn table_enter() -> bool {
    let o = PREV.try_lock().ok().and_then(|p| {
        let (t, c) = (&p.0, (sel()[0].max(0) as usize).min(p.0.len()));
        let ps = pstart(&t, c);
        let e = eol(t, ps);
        let cs = cells(t, ps, e)?;
        let i = act_cell(t, ps, e, c)?.min(cs.len() - 1);
        let g = table_group(t, ps);
        let k = g.iter().position(|r| r.0 == ps)?;
        Some(match g.iter().skip(k + 1).find(|r| !r.2) {
            Some(&(a, e2, _)) => { let cs2 = cells(t, a, e2)?; let c2 = *cs2.get(i.min(cs2.len() - 1))?; (raw_range(t, c2, (c2.as_ptr() as usize - t.as_ptr() as usize) / 2).1, None, 0) }
            None => (e, Some(format!("\r|{}", " |".repeat(cs.len()))), e + 2 + 2 * i),
        })
    });
    o.is_some_and(|(pos, row, caret)| {
        let at = if let Some(r) = row {
            send(EM_SETEVENTMASK, 0, 0); // без событий: иначе clamp_row_caret уводит каретку из конца строки за "|" внутрь, и новая строка разрывает старую (колонки росли с каждым Enter)
            set_sel(pos, pos);
            send(EM_SETEVENTMASK, 0, ENM_EVENTS);
            insert(&r); caret
        } else { pos };
        send(EM_EXSETSEL, 0, [at as i32; 2].as_ptr() as isize);
        true
    })
}
// Меню по ПКМ: пункты таблицы (над таблицей) и обычные пункты буфера. Каретка ставится под курсор, если клик вне выделения (как в стандартном меню).
// lParam - экранные координаты (-1 при вызове с клавиатуры: тогда берём позицию мыши и текущую строку).
// Меню картинки по ПКМ: открыть в программе просмотра, показать в Проводнике, удалить (файл - в корзину, строка со ссылкой - из заметки).
fn img_menu(c: [i32; 2], ps: usize, pe: usize, path: PathBuf) {
    unsafe {
        let mn = CreatePopupMenu();
        for (id, tx) in [(1, "Открыть в просмотрщике"), (2, "Показать в Проводнике"), (0, ""), (3, "Удалить")] { AppendMenuW(mn, if id == 0 { 0x800 } else { 0 }, id, w(tx).as_ptr()); }
        let r = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, MAIN.load(Relaxed), null());
        DestroyMenu(mn);
        match r {
            1 => { ShellExecuteW(0, w("open").as_ptr(), w(&path.to_string_lossy()).as_ptr(), null(), null(), 1); }
            2 => { ShellExecuteW(0, w("open").as_ptr(), w("explorer.exe").as_ptr(), w(&format!("/select,\"{}\"", path.display())).as_ptr(), null(), 1); }
            3 => {
                if !recycle(&path, &[]) { return; }
                img_clear();
                send(EM_EXSETSEL, 0, [ps as i32, pe as i32 + 1].as_ptr() as isize); // строка ссылки вместе с переводом строки
                insert("");
            }
            _ => {}
        }
    }
}
fn ctx_menu(h: isize, lp: isize) {
    let mut sp = xy(lp);
    let kb = sp == [-1, -1];
    if kb { unsafe { GetCursorPos(&mut sp); } }
    let mut p = sp;
    unsafe { ScreenToClient(h, &mut p); }
    if !kb && let Some((ps, pe, _, path)) = img_at(h, p) { return img_menu(sp, ps, pe, path); }
    let lk = if kb { None } else { link_at(h, p) }; // до смещения каретки: она раскрывает разметку и сдвигает текст
    let s = sel();
    let (lo, hi) = (s[0].min(s[1]), s[0].max(s[1]));
    let ci = if kb { lo } else { unsafe { SendMessageW(h, EM_CHARFROMPOS, 0, p.as_mut_ptr() as isize) }.max(0) as i32 };
    let tbl = if kb { in_table_row() } else { PREV.try_lock().ok().is_some_and(|pr| { let ps = pstart(&pr.0, ci as usize); !in_code(ps) && cells(&pr.0, ps, eol(&pr.0, ps)).is_some() }) };
    if !kb { // клик вне выделения: каретка под курсор (в таблице - в ячейку). Строка таблицы скрыта (1 пт): "внутри выделения" там проверяем по позиции в тексте ячейки, иначе выделение сбрасывалось и "Копировать" было недоступно
        let ps = PREV.try_lock().ok().map_or(0, |pr| pstart(&pr.0, ci as usize));
        let (x, y) = pos(ps);
        let at = if tbl { match cell_hit(h, ps, p, [x, y], false) { Some(Ok((o, ..))) => o, _ => ci } } else { ci };
        if !(lo != hi && (lo..=hi).contains(&at)) { if tbl { cell_click(h, ps, p, [x, y]); } else { send(EM_EXSETSEL, 0, [ci; 2].as_ptr() as isize); } }
    }
    let s = sel();
    let has = s[0] != s[1];
    let mut items: Vec<(usize, &str, bool)> = vec![];
    if lk.is_some() { items.extend([(10, "Открыть в браузере", true), (0, "", true)]); }
    if tbl { items.extend([(1, "Добавить строку", true), (2, "Добавить колонку", true), (8, "Удалить строку", true), (9, "Удалить колонку", true), (0, "", true)]); }
    items.extend([(6, "Отменить", send(EM_CANUNDO, 0, 0) != 0), (0, "", true), (3, "Вырезать", has), (4, "Копировать", has), (5, "Вставить", unsafe { [13u32, 8, 15, RegisterClipboardFormatW(w("PNG").as_ptr())].iter().any(|&f| IsClipboardFormatAvailable(f) != 0) }), (7, "Выделить всё", true)]);
    unsafe {
        let mn = CreatePopupMenu();
        for (id, t, on) in items { AppendMenuW(mn, if id == 0 { 0x800 } else if on { 0 } else { 1 }, id, w(t).as_ptr()); } // MF_SEPARATOR / MF_GRAYED
        let c = TrackPopupMenu(mn, 0x102, sp[0], sp[1], 0, h, null()); // TPM_RETURNCMD | TPM_RIGHTBUTTON
        DestroyMenu(mn);
        match c { 1 => { table_edit(false, false); } 2 => { table_edit(true, false); } 8 => { table_edit(false, true); } 9 => { table_edit(true, true); } 3 => { send(WM_CUT, 0, 0); } 4 => { send(WM_COPY, 0, 0); } 5 => { send(WM_PASTE, 0, 0); } 6 => { send(WM_UNDO, 0, 0); } 7 => { send(EM_EXSETSEL, 0, [0, -1].as_ptr() as isize); } 10 => { if let Some(u) = &lk { open_url(u); } } _ => {} }
    }
}
// ----- Картинки (как в Obsidian): строка целиком из ![[имя.png|300]] или ![alt|300](путь/имя.png). Декодирует и масштабирует WIC, рисует decorate. -----
// Вставка из буфера: файл "Pasted image ГГГГММДДЧЧММСС.png" в папку вложений рядом с заметкой и ![[имя]] в текст.
// shortcut: форматы WIC без кодека в системе (HEIC, AVIF без расширений Microsoft Store) не покажутся; SVG не поддержан; при каретке в строке видна только исходная запись.
const IMG_EXT: [&str; 14] = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "avif", "heic", "heif", "tif", "tiff", "ico", "jxr", "wdp"];
type ImgCache = HashMap<(PathBuf, [i32; 3]), (i32, i32, isize)>; // готовые битмапы по (файл, [макс. ширина, ширина, высота]); HBITMAP 0 - не открылась
static IDRAG: AtomicUsize = AtomicUsize::new(usize::MAX); // картинка, у которой тянут угол
static SCRT: AtomicI32 = AtomicI32::new(-1); // цель плавной прокрутки (px), -1 - не идёт
static IMGS: LazyLock<Mutex<ImgCache>> = LazyLock::new(Default::default);
fn img_clear() { let mut c = IMGS.lock().unwrap(); for (_, b) in c.drain() { if b.2 != 0 { unsafe { DeleteObject(b.2); } } } }
fn pct_dec(s: &str) -> String {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() { if b[i] == b'%' && let Some(Ok(v)) = b.get(i + 1..i + 3).map(|h| u8::from_str_radix(std::str::from_utf8(h).unwrap_or("zz"), 16)) { o.push(v); i += 3; } else { o.push(b[i]); i += 1; } }
    String::from_utf8_lossy(&o).into_owned()
}
fn guid(s: &str) -> [u8; 16] {
    let h: Vec<u8> = s.replace('-', "").as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect();
    let mut g = [0u8; 16];
    g[..4].copy_from_slice(&[h[3], h[2], h[1], h[0]]); g[4..6].copy_from_slice(&[h[5], h[4]]); g[6..8].copy_from_slice(&[h[7], h[6]]); g[8..].copy_from_slice(&h[8..]);
    g
}
// (цель, ширина, высота) из строки-картинки; размер "300" или "300x200" - последний сегмент после "|" в подписи.
fn img_ref(t: &[u16], ps: usize, pe: usize) -> Option<(String, i32, i32)> {
    if pe < ps + 5 || t[ps] != 33 || t[ps + 1] != 91 { return None; }
    let s = String::from_utf16_lossy(&t[ps..pe]);
    let s = s.trim();
    let (tg, alt) = if let Some(r) = s.strip_prefix("![[").and_then(|r| r.strip_suffix("]]")) { let (a, b) = r.split_once('|').unwrap_or((r, "")); (a.to_string(), b.to_string()) } else {
        let r = s.strip_prefix("![")?.strip_suffix(')')?;
        let (a, b) = r.split_once("](")?;
        let b = b.trim();
        (pct_dec(if let Some(q) = b.strip_prefix('<') { q.split('>').next()? } else { b.split(" \"").next()?.split(" '").next()? }), a.to_string()) // без <>: путь может содержать пробелы, отсекается только подпись ![](путь "подпись")
    };
    let tg = tg.split('#').next()?.trim().replace('\\', "/");
    if tg.starts_with("http") || !IMG_EXT.contains(&tg.rsplit('.').next()?.to_lowercase().as_str()) { return None; }
    let (sw, sh) = alt.rsplit('|').next().unwrap_or("").split_once('x').map_or((alt.rsplit('|').next().unwrap_or(""), ""), |p| p);
    Some((tg, sw.trim().parse().unwrap_or(0), sh.trim().parse().unwrap_or(0)))
}
// Жёсткая привязка: только папка вложений рядом с заметкой (как в Obsidian: "в подпапке текущей папки"), без поиска по хранилищу - чужие файлы не подтянутся.
const ATT: &str = "вложенные файлы";
fn img_find(target: &str) -> Option<PathBuf> {
    let p = CUR.lock().unwrap().as_ref()?.parent()?.join(ATT).join(target.rsplit('/').next()?);
    p.is_file().then_some(p)
}
fn att_dir() -> Option<PathBuf> { let d = CUR.lock().unwrap().as_ref()?.parent()?.join(ATT); std::fs::create_dir_all(&d).ok()?; Some(d) }
fn drop_files(hd: isize) -> Vec<PathBuf> {
    unsafe { (0..DragQueryFileW(hd, u32::MAX, null_mut(), 0)).map(|i| { let mut b = [0u16; 520]; let l = DragQueryFileW(hd, i, b.as_mut_ptr(), 520) as usize; PathBuf::from(String::from_utf16_lossy(&b[..l])) }).filter(|p| p.is_file()).collect() }
}
fn clip_files() -> Vec<PathBuf> { unsafe { if OpenClipboard(MAIN.load(Relaxed)) == 0 { return vec![]; } let h = GetClipboardData(15); let v = if h != 0 { drop_files(h) } else { vec![] }; CloseClipboard(); v } } // CF_HDROP
// Файлы (вставка из Проводника, перетаскивание) копируются в папку вложений (занятое имя - "имя 1.ext") и вставляются как ![[имя]]; без открытой заметки - ничего.
fn attach(src: &[PathBuf]) -> String {
    let Some(d) = att_dir() else { return String::new() };
    src.iter().filter_map(|p| {
        let (st, ex) = (p.file_stem()?.to_string_lossy().into_owned(), p.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy())));
        let mut to = d.join(p.file_name()?);
        if p.parent() != Some(d.as_path()) {
            for n in 1.. { if !to.exists() { break; } to = d.join(format!("{st} {n}{ex}")); }
            std::fs::copy(p, &to).ok()?;
        }
        Some(format!("![[{}]]", to.file_name()?.to_string_lossy()))
    }).collect::<Vec<_>>().join("\n")
}
// Картинка под точкой p (клиентские координаты): (начало абзаца, конец, прямоугольник картинки, путь). Строки обходятся как в decorate.
fn img_at(h: isize, p: [i32; 2]) -> Option<(usize, usize, [i32; 4], PathBuf)> {
    let prev = PREV.try_lock().ok()?;
    let t = &prev.0;
    let (mut line, mut last, mut rc) = ((send(EM_GETFIRSTVISIBLELINE, 0, 0).max(0) as usize).saturating_sub(1), usize::MAX, [0i32; 4]);
    unsafe { GetClientRect(h, &mut rc); }
    loop {
        let ci = send(EM_LINEINDEX, line, 0);
        if ci < 0 || ci as usize >= t.len() || ci as usize == last { return None; }
        let ci = ci as usize;
        last = ci;
        line += 1;
        let (x, y) = pos(ci);
        if y >= rc[3] { return None; }
        if ci > 0 && t[ci - 1] != 13 { continue; }
        let pe = eol(t, ci);
        let nx = send(EM_LINEINDEX, line, 0);
        if let Some((tg, rw, rh)) = img_ref(t, ci, pe) && let Some(pa) = img_find(&tg) && let Some((iw, ih, _)) = img_load(&pa, avail(h), rw, rh) {
            let lh = if nx > 0 { pos(nx as usize).1 - y } else { img_lh(h, READ.load(Relaxed) || prev.1 <= pe && prev.2 >= ci, ih) };
            if lh <= 0 { continue; }
            let iy = y + (lh - ih - 3).max(0);
            let r = [x, iy, x + iw, iy + ih];
            if p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3] { return Some((ci, pe, r, pa)); }
        }
    }
}
// У последнего абзаца документа следующей строки нет и высоту (строка текста + промежуток под картинку) узнать не у чего: берём оценку - обычная строка, у скрытой ссылки 4 px.
fn img_lh(h: isize, shown: bool, ih: i32) -> i32 { (if shown { (base_pt() * 1.4 * unsafe { GetDpiForWindow(h) }.max(96) as f32 / 72.0) as i32 } else { px(h, 4) }) + ih + 6 }
// Правый нижний угол картинки (14 px) - тянуть, чтобы менять ширину.
fn img_corner(r: &[i32; 4], p: [i32; 2]) -> bool { p[0] >= r[2] - 30 && p[1] >= r[3] - 30 }
// Перетаскивание угла: ширина пишется в ссылку как "|N" (в пикселях Obsidian = CSS, поэтому делим на масштаб экрана); остальное в ссылке остаётся.
fn img_resize(ps: usize, wpx: i32) {
    let Some(t) = PREV.try_lock().ok().map(|p| p.0.clone()) else { return };
    let (pe, w) = (eol(&t, ps), (wpx * 96 / px(RICH.load(Relaxed), 96)).max(24));
    let s = String::from_utf16_lossy(&t[ps..pe]);
    let st = s.trim();
    let new = if let Some(r) = st.strip_prefix("![[").and_then(|r| r.strip_suffix("]]")) { format!("![[{}|{w}]]", r.split('|').next().unwrap_or(r)) }
        else if let Some((a, b)) = st.strip_prefix("![").and_then(|r| r.split_once("](")) { format!("![{}|{w}]({b}", a.rsplit_once('|').filter(|(_, z)| z.chars().all(|c| c.is_ascii_digit() || c == 'x')).map_or(a, |(x, _)| x)) } else { return };
    send(EM_EXSETSEL, 0, [ps as i32, pe as i32].as_ptr() as isize);
    insert(&new);
}
// Битмап (32 бита, premultiplied BGRA, сверху вниз) нужного размера: заданная ширина/высота, иначе натуральный, но не шире maxw. Возвращает (ширина, высота, HBITMAP).
fn img_load(p: &Path, maxw: i32, rw: i32, rh: i32) -> Option<(i32, i32, isize)> {
    let key = (p.to_path_buf(), [maxw, rw, rh]);
    if let Some(&r) = IMGS.lock().unwrap().get(&key) { return (r.2 != 0).then_some(r); }
    type C4 = unsafe extern "system" fn(isize, isize, isize, isize, isize) -> i32;
    type C5 = unsafe extern "system" fn(isize, isize, isize, isize, isize, isize) -> i32;
    type CI = unsafe extern "system" fn(isize, isize, *const u8, i32, isize, f64, i32) -> i32;
    let (mut o, mut res) = ([0isize; 6], (0, 0, 0isize)); // o: фабрика, декодер, кадр, конвертер, масштабер
    let (mut nw, mut nh) = (0u32, 0u32);
    unsafe {
        CoInitializeEx(0, 2);
        let ok = (|| {
            if CoCreateInstance(guid("cacaf262-9370-4615-a13b-9f5539da4c0a").as_ptr(), 0, 1, guid("ec5ec8a9-c395-4314-9c77-54d7a935ff70").as_ptr(), &mut o[0]) < 0 { return false; }
            let f = w(&p.to_string_lossy());
            if transmute::<usize, C5>(vslot(o[0], 3))(o[0], f.as_ptr() as isize, 0, 0x8000_0000, 0, ptr(&mut o[1])) < 0 { return false; } // CreateDecoderFromFilename
            if c2(o[1], 13, 0, ptr(&mut o[2])) < 0 || c2(o[2], 3, ptr(&mut nw), ptr(&mut nh)) < 0 || nw == 0 || nh == 0 { return false; } // GetFrame(0), GetSize
            if c1(o[0], 10, ptr(&mut o[3])) < 0 || transmute::<usize, CI>(vslot(o[3], 8))(o[3], o[2], guid("6fddc324-4e03-4bfe-b185-3d77768dc910").as_ptr(), 0, 0, 0.0, 0) < 0 { return false; } // формат 32bppPBGRA
            let sc = |v: i32| px(RICH.load(Relaxed), v); // размеры Obsidian - CSS px: на экране с масштабом больше
            let dw = sc(if rw > 0 { rw } else { nw as i32 }).clamp(1, maxw.max(1));
            let dh = (if rw > 0 && rh > 0 { sc(rh) } else { (nh as i64 * dw as i64 / nw as i64) as i32 }).clamp(1, 8000);
            if c1(o[0], 11, ptr(&mut o[4])) < 0 || transmute::<usize, C4>(vslot(o[4], 8))(o[4], o[3], dw as isize, dh as isize, 3) < 0 { return false; } // масштабер Fant
            let bi = [40, dw, -dh, 1 | 32 << 16, 0, 0, 0, 0, 0, 0];
            let mut bits: *mut u32 = null_mut();
            let bm = CreateDIBSection(0, bi.as_ptr(), 0, &mut bits, 0, 0);
            if bm == 0 { return false; }
            if transmute::<usize, C4>(vslot(o[4], 7))(o[4], 0, dw as isize * 4, dw as isize * dh as isize * 4, bits as isize) < 0 { DeleteObject(bm); return false; } // CopyPixels
            res = (dw, dh, bm);
            true
        })();
        for &x in o.iter().rev() { c0(x, 2); } // Release
        let _ = ok;
    }
    let mut c = IMGS.lock().unwrap();
    let old: Vec<_> = c.keys().filter(|k| k.0 == key.0 && k.1[1..] == key.1[1..] && k.1[0] != key.1[0]).cloned().collect(); // тот же файл при другой ширине окна: старый битмап уже не нужен
    for k in old { if let Some(b) = c.remove(&k) { if b.2 != 0 { unsafe { DeleteObject(b.2); } } } }
    if c.len() > 48 || c.values().map(|b| b.0 as i64 * b.1 as i64 * 4).sum::<i64>() > 64 << 20 { for (_, b) in c.drain() { if b.2 != 0 { unsafe { DeleteObject(b.2); } } } } // shortcut: кэш сбрасывается целиком, а не по LRU; при смене ширины окна картинки перерисуются заново
    c.insert(key, res);
    (res.2 != 0).then_some(res)
}
fn paste_image() -> Option<String> {
    let (d, ext) = clip_raw(unsafe { RegisterClipboardFormatW(w("PNG").as_ptr()) }).map(|b| (b, "png")).or_else(|| clip_raw(8).filter(|d| d.len() > 40).map(|d| { // CF_DIB: добавляем 14-байтный заголовок BMP
        let u = |a: usize| u32::from_le_bytes(d[a..a + 4].try_into().unwrap());
        let bc = u16::from_le_bytes([d[14], d[15]]) as u32;
        let off = 14 + u(0) + if bc <= 8 { (if u(32) == 0 { 1 << bc } else { u(32) }) * 4 } else if u(16) == 3 && u(0) == 40 { 12 } else { 0 };
        ([&b"BM"[..], &(14 + d.len() as u32).to_le_bytes(), &[0; 4], &off.to_le_bytes(), &d].concat(), "bmp")
    }))?;
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t); }
    let name = format!("Pasted image {:04}{:02}{:02}{:02}{:02}{:02}.{ext}", t[0], t[1], t[3], t[4], t[5], t[6]);
    std::fs::write(att_dir()?.join(&name), d).ok()?;
    img_clear();
    Some(name)
}
// Как Obsidian при переименовании файла: ссылки на него во всех заметках хранилища переписываются - [[имя]], ![[имя.png|300]], [т](путь/имя.png); папки и алиасы сохраняются.
// shortcut: переименование папки пути в ссылках не обновляет; заметка открытая в редакторе перечитывается, если ссылки в ней изменились.
fn edit_between(s: &str, open: &str, close: &str, f: &dyn Fn(&str) -> Option<String>) -> String {
    let (mut o, mut r) = (String::new(), s);
    while let Some(i) = r.find(open) {
        let a = i + open.len();
        let Some(j) = r[a..].find(close).filter(|&j| !r[a..a + j].contains('\n')) else { break };
        o += &r[..a];
        o += &f(&r[a..a + j]).unwrap_or(r[a..a + j].to_string());
        r = &r[a + j..];
    }
    o + r
}
fn relink(old: &Path, new: &Path) {
    let (on, nn) = (old.file_name().unwrap_or_default().to_string_lossy().into_owned(), new.file_name().unwrap_or_default().to_string_lossy().into_owned());
    let md = on.to_lowercase().ends_with(".md");
    let (ot, nt) = if md { (on[..on.len() - 3].to_string(), nn.trim_end_matches(".md").to_string()) } else { (on.clone(), nn.clone()) };
    let wiki = |x: &str| { // "каталог/имя#раздел|алиас"
        let e = x.find(['|', '#']).unwrap_or(x.len());
        let sg = x[..e].rfind('/').map_or(0, |i| i + 1);
        let n = &x[sg..e];
        let nw = if n.to_lowercase() == ot.to_lowercase() { &nt } else if n.to_lowercase() == on.to_lowercase() { &nn } else { return None };
        Some(format!("{}{nw}{}", &x[..sg], &x[e..]))
    };
    let link = |x: &str| { // (путь) или (<путь с пробелами>)
        let (br, y) = if x.starts_with('<') { (true, x.trim_matches(['<', '>'])) } else { (false, x) };
        let sg = y.rfind('/').map_or(0, |i| i + 1);
        if pct_dec(&y[sg..]).to_lowercase() != on.to_lowercase() { return None; }
        Some(if br { format!("<{}{nn}>", &y[..sg]) } else { format!("{}{}", &y[..sg], nn.replace(' ', "%20")) })
    };
    let mut st = vec![ROOT.get().unwrap().clone()];
    let cur = CUR.lock().unwrap().clone();
    while let Some(d) = st.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { st.push(p); continue; }
            if p.extension().is_none_or(|x| !x.eq_ignore_ascii_case("md")) { continue; }
            let Ok(txt) = std::fs::read_to_string(&p) else { continue };
            let out = edit_between(&edit_between(&txt, "[[", "]]", &wiki), "](", ")", &link);
            if out != txt && write_atomic(&p, out.as_bytes()).is_ok() && cur.as_ref() == Some(&p) { load(p); }
        }
    }
    img_clear();
}
// Всё определяется по тексту и позиции (EM_CHARFROMPOS), а не по запомненным прямоугольникам: они устаревали при прокрутке. Общий разбор для клика и для курсора-руки.
static COPIED: AtomicUsize = AtomicUsize::new(usize::MAX); // блок кода, у которого на кнопке копирования сейчас галка (начало блока)
static LTIP: AtomicIsize = AtomicIsize::new(0); // подсказка с адресом ссылки
static LLNK: Mutex<Option<String>> = Mutex::new(None); // ссылка под курсором при последнем движении мыши
static TIP: Mutex<Vec<u16>> = Mutex::new(Vec::new()); // текст подсказки: указатель на него живёт до следующего запроса
enum A { Row(usize), Check(usize), Url(String), Fold(usize), Copy(usize) }
fn hit_at(h: isize, p: [i32; 2]) -> Option<A> {
    let ci = unsafe { SendMessageW(h, EM_CHARFROMPOS, 0, p.as_ptr() as isize) }.max(0) as usize;
    let (prev, fences) = (PREV.try_lock().ok()?, FENCES.try_lock().ok()?);
    let (t, lo, hi) = (&prev.0, prev.1, prev.2);
    let ci = vis_at(&fold_ranges(t), t, ci);
    if ci >= t.len() { return None; }
    let ps = pstart(t, ci);
    let pe = eol(t, ps);
    let k = fences.partition_point(|f| f.0 <= ps);
    let here = READ.load(Relaxed) || lo <= pe && hi >= ps; // как в decorate: при показе разметки квадрата и сетки нет
    if k > 0 && fences[k - 1].1 >= ps { // блок кода: ссылок нет, только кнопка копирования на его первой строке
        let (mut rc, y) = ([0i32; 4], pos(ps).1);
        unsafe { GetClientRect(h, &mut rc); }
        let r = copy_rect(rc[2], y, if pe + 1 < t.len() { pos(pe + 1).1 - y } else { 20 });
        return (fences[k - 1].0 == ps && p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3]).then_some(A::Copy(ps));
    }
    if head_level(t, ps) > 0 && p[0] < pos(ps).0 { return Some(A::Fold(ps)); } // значок слева от заголовка
    if cells(t, ps, pe).is_some_and(|c| !(here && is_sep(&c))) { return Some(A::Row(ps)); }
    if !here && let Some(m) = task_at(t, ps, pe) && (pos(m + 2).0..pos(m + 5).0).contains(&p[0]) { return Some(A::Check(m + 3)); }
    let span = link_spans(t, ps, pe).into_iter().find(|s| (s.0..s.3).contains(&ci) && t[s.0 + 1] != 91).map(|s| &t[s.2 + 2..s.3 - 1]);
    span.or_else(|| auto_urls(t, ps, pe).into_iter().find(|&(a, e)| (a..e).contains(&ci)).map(|(a, e)| &t[a..e])).map(|u| A::Url(String::from_utf16_lossy(u)))
} // замки отпущены при выходе: действия по клику вызывают перестилизацию
// Адрес ссылки под точкой p: в тексте или в ячейке таблицы (для подсказки и пункта меню).
fn link_at(h: isize, p: [i32; 2]) -> Option<String> {
    match hit_at(h, p)? { A::Url(u) => Some(u), A::Row(ps) => { let (x, y) = pos(ps); match cell_hit(h, ps, p, [x, y], true) { Some(Err(u)) => Some(u), _ => None } } _ => None }
}
// Код блока без ограждений - в буфер; на кнопке на секунду появляется галка.
fn copy_code(ps: usize) -> bool {
    let end = FENCES.try_lock().ok().and_then(|f| f.iter().find(|u| u.0 == ps).map(|u| u.1));
    let Some(c) = end.and_then(|e| PREV.try_lock().ok().map(|p| { let (a, b) = (eol(&p.0, ps) + 1, pstart(&p.0, e).saturating_sub(1)); p.0[a.min(b)..b].to_vec() })) else { return false };
    clip_md(&c);
    COPIED.store(ps, Relaxed);
    unsafe { InvalidateRect(RICH.load(Relaxed), &copy_at(ps), 0); SetTimer(MAIN.load(Relaxed), 6, 1200, 0); }
    true
}
// Ссылка открывается только по Ctrl+клику, обычный клик ставит каретку (в ячейке таблицы - в текст под курсором).
fn link_click(h: isize, lp: isize, ctrl: bool) -> bool {
    let p = xy(lp);
    match hit_at(h, p) {
        Some(A::Row(ps)) => { let (x, y) = pos(ps); match ctrl.then(|| cell_hit(h, ps, p, [x, y], true)).flatten() { Some(Err(u)) => open_url(&u), _ => cell_click(h, ps, p, [x, y]) } }
        Some(A::Check(i)) => toggle(i), Some(A::Fold(ps)) => { toggle_fold(ps); true } Some(A::Copy(ps)) => copy_code(ps), Some(A::Url(u)) => ctrl && open_url(&u), None => false,
    }
}
// Рука там, где клик что-то делает: ссылка в тексте и в ячейке, флажок задачи, значок свёртки.
fn hand(h: isize, p: [i32; 2]) -> bool {
    match hit_at(h, p) { Some(A::Row(ps)) => { let (x, y) = pos(ps); matches!(cell_hit(h, ps, p, [x, y], true), Some(Err(_))) } Some(_) => true, None => false }
}
unsafe extern "system" fn rich_proc(h: isize, m: u32, wp: usize, lp: isize) -> isize {
    if m == WM_COPY || m == WM_CUT { copy_md(); if m == WM_CUT { send(EM_REPLACESEL, 1, [0u16].as_ptr() as isize); } return 0; }
    if m == WM_PASTE && paste() { return 0; }
    if m == 0x233 { // WM_DROPFILES (родная цель перетаскивания RichEdit снята при создании): файлы во вложения и ссылки в текст
        let mut p = [0i32; 2];
        unsafe { DragQueryPoint(wp as isize, &mut p); }
        let fs = drop_files(wp as isize);
        unsafe { DragFinish(wp as isize); }
        let a = attach(&fs);
        if !a.is_empty() { let ci = unsafe { SendMessageW(h, EM_CHARFROMPOS, 0, p.as_ptr() as isize) }.max(0) as i32; send(EM_EXSETSEL, 0, [ci, ci].as_ptr() as isize); insert(&a); }
        return 0;
    }
    if m == WM_TIMER && wp == 77 { // плавная прокрутка колеса: шаг в 30% оставшегося пути
        let (t, mut c) = (SCRT.load(Relaxed), [0i32; 2]);
        send(EM_GETSCROLLPOS, 0, c.as_mut_ptr() as isize);
        let d = t - c[1];
        let st = if d.abs() <= 2 { d } else { d * 3 / 10 };
        let mut n = [0i32, c[1] + st];
        if d != 0 { send(EM_SETSCROLLPOS, 0, n.as_ptr() as isize); send(EM_GETSCROLLPOS, 0, n.as_mut_ptr() as isize); }
        if d == 0 || n[1] == c[1] { unsafe { KillTimer(h, 77); } SCRT.store(-1, Relaxed); } // дошли или упёрлись в край
        return 0;
    }
    let pt = xy(lp);
    if m == 0x200 { // WM_MOUSEMOVE: при смене ссылки под курсором показанная подсказка гаснет (TTM_POP), новая появится после паузы
        let u = link_at(h, pt);
        let mut l = LLNK.lock().unwrap();
        if *l != u { *l = u; unsafe { SendMessageW(LTIP.load(Relaxed), 0x41C, 0, 0); } }
    }
    if m == WM_LBUTTONDOWN && let Some((ps, pe, r, _)) = img_at(h, pt) {
        unsafe { SetFocus(h); }
        if img_corner(&r, pt) { IDRAG.store(ps, Relaxed); unsafe { SetCapture(h); } } else { send(EM_EXSETSEL, 0, [pe as i32; 2].as_ptr() as isize); } // угол - размер, иначе каретка в строку: исходный текст над картинкой
        return 0;
    }
    if m == 0x202 && IDRAG.load(Relaxed) != usize::MAX { // WM_LBUTTONUP: конец протяжки угла
        let ps = IDRAG.swap(usize::MAX, Relaxed);
        unsafe { ReleaseCapture(); }
        img_resize(ps, pt[0] - pos(ps).0);
        return 0;
    }
    if m == 0x20 && (lp & 0xFFFF) == 1 { // WM_SETCURSOR над клиентской областью: рука вместо I-образного курсора
        let mut c = [0i32; 2];
        unsafe { GetCursorPos(&mut c); ScreenToClient(h, &mut c); }
        if img_at(h, c).is_some_and(|a| img_corner(&a.2, c)) { unsafe { SetCursor(LoadCursorW(0, 32642)); } return 1; } // IDC_SIZENWSE
        if hand(h, c) { unsafe { SetCursor(LoadCursorW(0, 32649)); } return 1; } // IDC_HAND
    }
    if (m == 0x203 || matches!(m, 0x200 | 0x202) && DANCH.load(Relaxed) >= 0) && table_mouse(h, m, wp, lp) { if m == 0x203 { unsafe { SetFocus(h); } } return 0; }
    if m == WM_LBUTTONDOWN && link_click(h, lp, wp & 8 != 0) {
        unsafe { SetFocus(h); } // обработанный нами клик не доходит до стандартной обработки, которая ставит фокус: ввод уходил в дерево (поиск по буквам, звук ошибки) или в поле заголовка
        if row_at(h, pt).1.is_some() { DANCH.store(sel()[0], Relaxed); unsafe { SetCapture(h); } } // начало протяжки в таблице
        return 0;
    }
    if m == WM_CONTEXTMENU { ctx_menu(h, lp); return 0; }
    let (mut up, mut rg) = ([0i32; 4], 0);
    if m == WM_PAINT { unsafe { GetUpdateRect(h, &mut up, 0); rg = CreateRectRgn(0, 0, 0, 0); GetUpdateRgn(h, rg, 0); } } // до родной отрисовки: после неё область уже валидна
    let r = unsafe { CallWindowProcW(OLD_RICH.load(Relaxed), h, m, wp, lp) };
    if m == WM_PAINT { decorate(h, up, rg); unsafe { DeleteObject(rg); } }
    if m == 0x7 { unsafe { RevokeDragDrop(h); DragAcceptFiles(h, 1); } CARETOFF.store(false, Relaxed); sync_caret(); } // свою цель перетаскивания RichEdit могло зарегистрировать позже создания // WM_SETFOCUS: каретка создана заново, счётчик скрытия обнулился
    r
}

// ===== Интерфейс: панель кнопок (свой класс, рисует в память), дерево заметок (SysTreeView32), разделитель =====
static BAR: AtomicIsize = AtomicIsize::new(0); static TREE: AtomicIsize = AtomicIsize::new(0); static FIND: AtomicIsize = AtomicIsize::new(0);
static SBW: AtomicI32 = AtomicI32::new(240); // ширина дерева (px при 96 dpi)
static SEARCH: AtomicBool = AtomicBool::new(false); static NOMATCH: AtomicBool = AtomicBool::new(false); static CURM: AtomicUsize = AtomicUsize::new(0);
static SRCH: [AtomicIsize; 4] = [AtomicIsize::new(0), AtomicIsize::new(0), AtomicIsize::new(0), AtomicIsize::new(0)]; // счётчик, вверх, вниз, закрыть
static SBOFF: AtomicBool = AtomicBool::new(false); static DRAG: AtomicBool = AtomicBool::new(false);
static HOT: AtomicI32 = AtomicI32::new(-1); static PRESS: AtomicI32 = AtomicI32::new(-1);
static BRUSH: AtomicIsize = AtomicIsize::new(0); // фон поля поиска по теме
static NODES: Mutex<Vec<(PathBuf, bool)>> = Mutex::new(Vec::new()); // пути узлов дерева (индекс - в lParam узла) и "дети загружены"
static ICONS: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)]; // индексы значков системного списка: файл, папка
// Кнопки: (глиф Segoe MDL2 Assets, цвет RGB, команда, подсказка); команда 0 - промежуток. Коды глифов сверены с learn.microsoft.com (segoe-ui-symbol-font), Strikethrough - проверить глазами.
const BTNS: &[(u16, u32, u16, &str)] = &[
    (0xE700, 0xD0D0D0, 18, "Показать / скрыть дерево (Ctrl+.)"), (0xE838, 0xF0C83C, 1, "Выбрать папку заметок"), (0, 0, 0, ""),
    (0xE710, 0x4CCB6C, 2, "Новая заметка (Ctrl+N)"), (0xE787, 0x50B4E6, 3, "Заметка на сегодня"), (0xE74D, 0xF06464, 4, "Удалить в корзину (Del в дереве)"), (0, 0, 0, ""),
    (0xE890, 0xD0D0D0, 5, "Показать разметку"), (0xE8E8, 0x8C78F0, 6, "Крупнее"), (0xE8E7, 0x8C78F0, 7, "Мельче"), (0, 0, 0, ""),
    (0xE8DD, 0xF0B440, 8, "Жирный (Ctrl+B)"), (0xE8DB, 0xF05A5A, 9, "Курсив (Ctrl+I)"), (0xE8DC, 0x46C8E6, 10, "Подчёркнутый (Ctrl+U)"), (0xEDE0, 0xE664C8, 11, "Зачёркнутый"),
    (0xE943, 0x3CC8A0, 12, "Код"), (0xE7E6, 0xF0E63C, 13, "Выделение ==текст=="), (0xE71B, 0x50C8F0, 14, "Ссылка (Ctrl+K)"), (0xE73A, 0x78B4F0, 23, "Список задач"), (0xE80A, 0x78DC78, 21, "Таблица"), (0, 0, 0, ""),
    (0xE706, 0xF0D23C, 15, "Тема (Ctrl+T)"), (0xE897, 0x3CA0F0, 16, "Справка"), (0xE718, 0xF064B4, 17, "Поверх окон"), (0xE73F, 0x50C8B4, 22, "Мини-режим (крестик окна)"), (0xE721, 0xD0D0D0, 19, "Поиск (Ctrl+F)"),
];
fn px(h: isize, n: i32) -> i32 { n * unsafe { GetDpiForWindow(h) }.max(96) as i32 / 96 }
fn rgb(c: u32) -> u32 { (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 }
fn mix(a: u32, b: u32, p: u32) -> u32 { (0..3).fold(0, |r, i| r | (((a >> (8 * i) & 255) * (100 - p) + (b >> (8 * i) & 255) * p) / 100) << (8 * i)) }
fn on(id: u16) -> bool { match id { 19 => SEARCH.load(Relaxed), 18 => !SBOFF.load(Relaxed), 5 => READ.load(Relaxed), 17 => PIN.load(Relaxed), _ => false } }
// Прямоугольники кнопок по индексу BTNS (у промежутка - пустой).
fn bar_rects(h: isize) -> Vec<[i32; 4]> {
    let (bs, mut x) = (px(h, 34), px(h, 6));
    BTNS.iter().map(|b| if b.2 == 0 { x += bs / 3; [x, 0, x, 0] } else { x += bs; [x - bs, 0, x, bs] }).collect()
}
fn bar_hit(h: isize, lp: isize) -> i32 {
    let [x, y] = xy(lp);
    bar_rects(h).iter().position(|r| r[2] > r[0] && x >= r[0] && x < r[2] && y >= r[1] && y < r[3]).map_or(-1, |i| i as i32)
}
fn bar_paint(h: isize) {
    unsafe {
        let mut ps = [0isize; 9];
        let hdc = BeginPaint(h, &mut ps);
        let mut rc = [0i32; 4];
        GetClientRect(h, &mut rc);
        let (wd, bh) = (rc[2], rc[3]);
        let (m, bm) = (CreateCompatibleDC(hdc), CreateCompatibleBitmap(hdc, wd, bh)); // в память и одним BitBlt: без мерцания при наведении
        SelectObject(m, bm);
        rect(m, 0, 0, wd, bh, th(2));
        rect(m, 0, bh - 1, wd, 1, mix(th(2), th(1), 12));
        let f = CreateFontW(-(bh * 46 / 100), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe MDL2 Assets").as_ptr());
        SelectObject(m, f);
        SetBkMode(m, 1);
        let hot = HOT.load(Relaxed);
        let glyph = |m: isize, r: [i32; 4], g: u16, col: u32| { let mut z = [0i32; 2]; GetTextExtentPoint32W(m, &g, 1, &mut z); SetTextColor(m, col); TextOutW(m, r[0] + (r[2] - r[0] - z[0]) / 2, (r[3] - z[1]) / 2, &g, 1); };
        let rs = bar_rects(h);
        for (i, b) in BTNS.iter().enumerate().filter(|b| b.1.2 != 0) {
            let r = rs[i];
            if on(b.2) { rect(m, r[0], r[1] + 3, r[2] - r[0], r[3] - r[1] - 7, mix(th(2), th(5), 28)); } else if hot == i as i32 { rect(m, r[0], r[1] + 3, r[2] - r[0], r[3] - r[1] - 7, mix(th(2), th(1), 14)); }
            glyph(m, r, b.0, if DARK.load(Relaxed) { rgb(b.1) } else { mix(rgb(b.1), 0, 30) });
        }
        BitBlt(hdc, 0, 0, wd, bh, m, 0, 0, 0x00CC_0020);
        DeleteDC(m); DeleteObject(bm); DeleteObject(f);
        EndPaint(h, &ps);
    }
}
unsafe extern "system" fn bar_proc(h: isize, m: u32, wp: usize, lp: isize) -> isize {
    let id = |i: i32| if i < 0 { 0 } else { BTNS[i as usize].2 as usize };
    unsafe {
        match m {
            0x0F => { bar_paint(h); 0 } // WM_PAINT
            0x14 => 1, // WM_ERASEBKGND: фон рисует WM_PAINT
            0x200 => { // WM_MOUSEMOVE
                let i = bar_hit(h, lp);
                if HOT.swap(i, Relaxed) != i { TrackMouseEvent(&mut [24 | 2 << 32, h as usize, 0]); InvalidateRect(h, null(), 0); } // TME_LEAVE
                0
            }
            0x2A3 => { HOT.store(-1, Relaxed); InvalidateRect(h, null(), 0); 0 } // WM_MOUSELEAVE
            0x201 => { PRESS.store(bar_hit(h, lp), Relaxed); SetCapture(h); 0 } // WM_LBUTTONDOWN
            0x202 => { // WM_LBUTTONUP: команда, если отпустили на той же кнопке
                ReleaseCapture();
                let (i, p) = (bar_hit(h, lp), PRESS.swap(-1, Relaxed));
                if i >= 0 && i == p { SendMessageW(MAIN.load(Relaxed), WM_COMMAND, id(i), 0); }
                0
            }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
// Подсказки (tooltips_class32, TTF_SUBCLASS): прямоугольники кнопок не зависят от ширины окна, поэтому добавляются один раз.
fn bar_tips(bar: isize) {
    unsafe {
        let tt = CreateWindowExW(8, w("tooltips_class32").as_ptr(), null(), 0x8000_0003, 0, 0, 0, 0, bar, 0, 0, null_mut()); // WS_EX_TOPMOST, WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX
        SendMessageW(tt, 0x418, 0, px(bar, 320) as isize); // TTM_SETMAXTIPWIDTH
        for (i, r) in bar_rects(bar).iter().enumerate().take(BTNS.len()).filter(|r| r.1[2] > r.1[0]) {
            let t: &'static [u16] = Box::leak(w(BTNS[i].3).into_boxed_slice());
            let ti = TipInfo { cb: size_of::<TipInfo>() as u32, flags: 0x10, hwnd: bar, id: i + 1, rc: *r, inst: 0, text: t.as_ptr(), param: 0, res: 0 }; // TTF_SUBCLASS
            SendMessageW(tt, 0x432, 0, &ti as *const TipInfo as isize); // TTM_ADDTOOLW
        }
    }
}
// Раскладка: панель сверху, слева дерево, 5-px разделитель, справа редактор; поле поиска у правого края панели.
// Поле заголовка: имя файла без расширения. Enter или уход фокуса переименовывает файл; Esc возвращает прежнее имя. Текст заметки с ним не связан (Ctrl+A, Del его не трогают).
static TITLE: AtomicIsize = AtomicIsize::new(0); static TON: AtomicBool = AtomicBool::new(false);
fn has_note() -> bool { CUR.try_lock().is_ok_and(|c| c.is_some()) }
fn note_stem() -> String { CUR.try_lock().ok().and_then(|c| c.as_ref().map(|p| p.file_stem().unwrap_or_default().to_string_lossy().into_owned())).unwrap_or_default() }
fn title_text() { unsafe { SetWindowTextW(TITLE.load(Relaxed), w(&note_stem()).as_ptr()); } }
fn title_sync() { title_text(); let on = has_note(); if TON.swap(on, Relaxed) != on { layout(); } }
fn find_item(h: isize, p: &std::path::Path) -> isize {
    let mut c = tmsg(0x110A, 4, h);
    while c != 0 {
        let np = node_path(c);
        if np.as_deref() == Some(p) { return c; }
        if np.is_some_and(|n| p.starts_with(n)) { let r = find_item(c, p); if r != 0 { return r; } }
        c = tmsg(0x110A, 1, c);
    }
    0
}
// Имя файла из ввода: без запрещённых в Windows символов, пробелов по краям и точки в конце.
fn clean_name(s: &str) -> String { s.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect::<String>().trim().trim_end_matches('.').to_string() }
fn title_commit() {
    let Some(old) = CUR.lock().unwrap().clone() else { return };
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(TITLE.load(Relaxed), b.as_mut_ptr(), 256) }.max(0) as usize;
    let name = clean_name(&String::from_utf16_lossy(&b[..n]));
    let new = old.with_file_name(format!("{name}.{}", old.extension().unwrap_or_default().to_string_lossy()));
    if name.is_empty() || new == old { return title_text(); }
    if new.exists() && new.to_string_lossy().to_lowercase() != old.to_string_lossy().to_lowercase() { title_text(); return set_title("такое имя уже есть"); } // смена только регистра - допустима
    if !flush() || std::fs::rename(&old, &new).is_err() { return title_text(); }
    *CUR.lock().unwrap() = Some(new.clone()); // до перечитывания дерева: выбор нового узла тогда не перечитает файл
    relink(&old, &new);
    let it = find_item(tmsg(0x110A, 0, 0), &old); // узел правим на месте: перечитывание дерева роняло выбор и оставляло старое имя
    if it != 0 {
        let i = item_param(it);
        if let Some(n) = NODES.lock().unwrap().get_mut(i) { n.0 = new.clone(); }
        let t = w(&new.file_stem().unwrap_or_default().to_string_lossy());
        let mut tv = [0x11isize, it, 0, t.as_ptr() as isize, 0, 0, 0]; // TVITEMW: TVIF_TEXT | TVIF_HANDLE
        tmsg(0x113F, 0, tv.as_mut_ptr() as isize); // TVM_SETITEMW
    }
    title_text(); set_title("");
}
fn layout() {
    let m = MAIN.load(Relaxed);
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(m, &mut rc); }
    let (w, h, bs) = (rc[2], rc[3], px(m, 34));
    let sb = if SBOFF.load(Relaxed) { 0 } else { px(m, SBW.load(Relaxed)).min(w / 2) };
    let x0 = if sb > 0 { sb + px(m, 5) } else { 0 };
    let (eh, on) = (px(m, 26), SEARCH.load(Relaxed));
    let sf = if on { px(m, 38) } else { 0 }; // полоса поиска над редактором
    let tf = if has_note() { px(m, 46) } else { 0 }; // поле заголовка (имя файла) над текстом
    unsafe {
        MoveWindow(BAR.load(Relaxed), 0, 0, w, bs, 1);
        ShowWindow(TREE.load(Relaxed), if sb > 0 { 5 } else { 0 });
        MoveWindow(TREE.load(Relaxed), 0, bs, sb, (h - bs).max(0), 1);
        MoveWindow(RICH.load(Relaxed), x0, bs + sf + tf, (w - x0).max(0), (h - bs - sf - tf).max(0), 1);
        MoveWindow(TITLE.load(Relaxed), x0 + px(m, 14), bs + sf + px(m, 7), (w - x0 - px(m, 24)).max(0), px(m, 34), 1);
        ShowWindow(TITLE.load(Relaxed), if tf > 0 { 5 } else { 0 });
        // Полоса: поле, счётчик, "вверх", "вниз", "закрыть"
        let (mut x, y) = (x0 + px(m, 10), bs + (sf - eh) / 2);
        let ew = px(m, 240).min((w - x - px(m, 210)).max(px(m, 80)));
        MoveWindow(FIND.load(Relaxed), x, y, ew, eh, 1);
        x += ew + px(m, 8);
        for (c, cw) in SRCH.iter().zip([px(m, 130), px(m, 30), px(m, 30), px(m, 30)]) { MoveWindow(c.load(Relaxed), x, y, cw, eh, 1); x += cw; }
        for c in SRCH.iter().map(|c| c.load(Relaxed)).chain([FIND.load(Relaxed)]) { ShowWindow(c, if on { 5 } else { 0 }); }
        InvalidateRect(m, null(), 1);
    }
}
// Тема для элементов вне RichEdit. "DarkMode_Explorer" - недокументированное имя темы (описано сторонними авторами, работает с Win10 1809); без него дерево остаётся светлым.
fn apply_theme() {
    unsafe {
        let t = TREE.load(Relaxed);
        SendMessageW(t, 0x111D, 0, th(2) as isize); SendMessageW(t, 0x111E, 0, th(1) as isize); // TVM_SETBKCOLOR / TVM_SETTEXTCOLOR
        let tn = w(if DARK.load(Relaxed) { "DarkMode_Explorer" } else { "Explorer" });
        for h in [t, RICH.load(Relaxed)] { SetWindowTheme(h, tn.as_ptr(), null()); } // у RichEdit тема меняет полосу прокрутки
        let old = BRUSH.swap(CreateSolidBrush(th(0)), Relaxed);
        if old != 0 { DeleteObject(old); }
        for h in SRCH.iter().map(|c| c.load(Relaxed)).chain([BAR.load(Relaxed), FIND.load(Relaxed), TITLE.load(Relaxed), MAIN.load(Relaxed)]) { InvalidateRect(h, null(), 1); }
    }
}
// ----- Дерево заметок -----
fn tmsg(m: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(TREE.load(Relaxed), m, wp, lp) } }
fn dir_items(d: &std::path::Path) -> Vec<(String, PathBuf, bool)> {
    let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| {
        let (p, n) = (e.path(), e.file_name().to_string_lossy().into_owned());
        let dir = p.is_dir();
        (!n.starts_with('.') && n != ATT && (dir || matches!(p.extension().and_then(|x| x.to_str()), Some("md" | "txt")))).then(|| (if dir { n } else { p.file_stem().map_or(n, |s| s.to_string_lossy().into_owned()) }, p, dir))
    }).collect();
    v.sort_by_key(|x| (!x.2, x.0.to_lowercase()));
    v
}
fn tree_item(parent: isize, text: &str, path: PathBuf, dir: bool) -> isize {
    let idx = { let mut n = NODES.lock().unwrap(); n.push((path, false)); n.len() - 1 };
    let (t, ic) = (w(text), ICONS[dir as usize].load(Relaxed));
    // TVIF_TEXT | IMAGE | PARAM | SELECTEDIMAGE | CHILDREN; у папки "есть дети": стрелка раскрытия появляется до загрузки содержимого
    let mut ins = TvIns { parent, after: -0xFFFE, mask: 1 | 2 | 4 | 0x20 | 0x40, h_item: 0, state: 0, smask: 0, text: t.as_ptr(), cch: 0, img: ic, simg: ic, kids: dir as i32, param: idx as isize, pad: [0; 24] };
    tmsg(0x1132, 0, ptr(&mut ins)) // TVM_INSERTITEMW
}
fn tree_fill(parent: isize, d: &std::path::Path) { for (n, p, dir) in dir_items(d) { tree_item(parent, &n, p, dir); } }
fn item_param(h: isize) -> usize { let mut it = [0x14isize, h, 0, 0, 0, 0, 0]; tmsg(0x113E, 0, it.as_mut_ptr() as isize); it[6] as usize } // TVM_GETITEMW: TVIF_PARAM | TVIF_HANDLE
fn node_path(h: isize) -> Option<PathBuf> { NODES.lock().unwrap().get(item_param(h)).map(|n| n.0.clone()) }
fn sel_item() -> isize { tmsg(0x110A, 9, 0) } // TVM_GETNEXTITEM, TVGN_CARET
fn tree_reset() {
    let root = ROOT.get().unwrap();
    tmsg(0x1101, 0, -0x10000); // TVM_DELETEITEM(TVI_ROOT): всё
    NODES.lock().unwrap().clear();
    let r = tree_item(-0x10000, &root.file_name().map_or("Jot".into(), |n| n.to_string_lossy().into_owned()), root.clone(), true);
    NODES.lock().unwrap()[0].1 = true; // до раскрытия: TVN_ITEMEXPANDING не должен грузить второй раз
    tree_fill(r, root);
    tmsg(0x1102, 2, r); // TVM_EXPAND, TVE_EXPAND
}
// Поиск по имени и тексту заметок: плоский список совпадений под корнем (не больше 500).
fn tree_search(q: &str) {
    fn walk(d: &std::path::Path, out: &mut Vec<PathBuf>, q: &str) {
        for (n, p, dir) in dir_items(d) {
            if out.len() >= 500 { return; }
            if dir { walk(&p, out, q); } else if n.to_lowercase().contains(q) || std::fs::read_to_string(&p).is_ok_and(|t| t.to_lowercase().contains(q)) { out.push(p); }
        }
    }
    let root = ROOT.get().unwrap();
    let mut v = vec![];
    walk(root, &mut v, &q.to_lowercase());
    tmsg(0x1101, 0, -0x10000);
    NODES.lock().unwrap().clear();
    let r = tree_item(-0x10000, &format!("Найдено: {}", v.len()), root.clone(), true);
    NODES.lock().unwrap()[0].1 = true;
    for p in v { tree_item(r, &p.strip_prefix(root).unwrap_or(&p).with_extension("").to_string_lossy(), p, false); }
    tmsg(0x1102, 2, r);
}
fn tree_reload(h: isize) {
    img_clear(); // файлы могли появиться или исчезнуть
    let Some(d) = node_path(h) else { return };
    QUIET.store(true, Relaxed);
    loop { let c = tmsg(0x110A, 4, h); if c == 0 { break; } tmsg(0x1101, 0, c); } // дети по одному: TVGN_CHILD, TVM_DELETEITEM
    if let Some(n) = NODES.lock().unwrap().get_mut(item_param(h)) { n.1 = true; } // иначе раскрытие загрузит детей второй раз
    tree_fill(h, &d);
    tmsg(0x1102, 2, h);
    QUIET.store(false, Relaxed);
}
fn tree_select(h: isize, p: &std::path::Path) {
    let mut c = tmsg(0x110A, 4, h);
    while c != 0 { if node_path(c).as_deref() == Some(p) { tmsg(0x110B, 9, c); return; } c = tmsg(0x110A, 1, c); } // TVGN_NEXT / TVM_SELECTITEM(TVGN_CARET)
}
// Уведомления дерева: раскрытие папки подгружает содержимое, выбор заметки открывает её, Del - в корзину.
// NM_CUSTOMDRAW дерева: выбранный узел, пока фокус не в дереве, красится слабым цветом на всю строку (родная неактивная подсветка в тёмной теме почти не видна).
// Смещения NMTVCUSTOMDRAW на x64: стадия +24, hdc +32, rc +40, состояние +64. Состояние без CDIS_SELECTED - дерево само подсветку не рисует.
fn tree_draw(lp: isize) -> Option<isize> {
    unsafe {
        let b = lp as *mut u8;
        if *(b.add(16) as *const u32) != 0xFFFF_FFF4 { return None; }
        let (t, stage) = (TREE.load(Relaxed), *(b.add(24) as *const u32));
        if stage == 1 { return Some(0x20); } // CDRF_NOTIFYITEMDRAW
        // Текущая заметка без фокуса (у дерева нет SHOWSELALWAYS, своё выделение тема не рисует): бледная полоса и фон подписи. Заливка до элемента может быть стёрта темой, фон текста - нет.
        if stage != 0x10001 || *(b.add(56) as *const isize) != SendMessageW(t, 0x110A, 9, 0) || GetFocus() == t { return Some(0); }
        let (rc, mut cr, c) = (*(b.add(40) as *const [i32; 4]), [0i32; 4], if DARK.load(Relaxed) { mix(th(2), 0xFFFFFF, 15) } else { mix(th(2), 0, 15) });
        GetClientRect(t, &mut cr);
        rect(*(b.add(32) as *const isize), 0, rc[1], cr[2], rc[3] - rc[1], c);
        *(b.add(84) as *mut u32) = c; // clrTextBk
        Some(2) // CDRF_NEWFONT
    }
}
fn tree_notify(lp: isize) {
    let n = unsafe { &*(lp as *const NmTv) };
    match n.hdr.code {
        0xFFFF_FE3A if n.action == 2 => { // TVN_ITEMEXPANDINGW, TVE_EXPAND
            let (h, i) = (n.new[1], n.new[6] as usize);
            let d = { let mut v = NODES.lock().unwrap(); v.get_mut(i).filter(|x| !x.1).map(|x| { x.1 = true; x.0.clone() }) };
            if let Some(d) = d { tree_fill(h, &d); }
        }
        0xFFFF_FE3D => if let Some(p) = { let v = NODES.lock().unwrap().get(n.new[6] as usize).map(|x| x.0.clone()); v }.filter(|p| p.is_file() && !QUIET.load(Relaxed)) { open_file(p); if n.action == 1 { unsafe { SetFocus(RICH.load(Relaxed)); } } }, // TVN_SELCHANGEDW; выбор мышью (TVC_BYMOUSE) - сразу в редактор
        0xFFFF_FE64 if unsafe { *((lp as *const u8).add(24) as *const u16) } == 0x2E => delete_sel(), // TVN_KEYDOWN, VK_DELETE
        0xFFFF_FE64 if unsafe { *((lp as *const u8).add(24) as *const u16) } == 0x71 => { tmsg(0x1141, 0, sel_item()); } // F2: правка подписи
        0xFFFF_FE34 => { // TVN_ENDLABELEDITW: NMTVDISPINFOW = заголовок + TVITEMW; при отмене pszText = 0
            let it = unsafe { &*((lp as *const isize).add(3) as *const [isize; 7]) };
            if it[3] != 0 { let s = unsafe { let q = it[3] as *const u16; String::from_utf16_lossy(std::slice::from_raw_parts(q, (0..).take_while(|&i| *q.add(i) != 0).count())) }; tree_rename(it[1], &s); }
        }
        0xFFFF_FE38 | 0xFFFF_FE37 => { let h = n.new[1]; if node_path(h).is_some_and(|p| p.is_file()) { DRAGR.store(n.hdr.code == 0xFFFF_FE37, Relaxed); DRAGF.store(h, Relaxed); unsafe { SetCapture(MAIN.load(Relaxed)); } } } // TVN_BEGINDRAGW / TVN_BEGINRDRAGW: мышь забирает главное окно (WM_MOUSEMOVE/WM_LBUTTONUP)
        0xFFFF_FE64 if unsafe { GetKeyState(0x11) < 0 && matches!(*((lp as *const u8).add(24) as *const u16), 0x58 | 0x43 | 0x56) } => match unsafe { *((lp as *const u8).add(24) as *const u16) } { 0x58 => tree_copy(true), 0x43 => tree_copy(false), _ => tree_paste(target_dir().1) }, // Ctrl+X / C / V
        0xFFFF_FFFB => tree_menu(), // NM_RCLICK
        _ => {}
    }
}
// ----- Файлы -----
fn open_file(p: PathBuf) {
    if CUR.lock().unwrap().as_ref() != Some(&p) && flush() { load(p); }
}
// Читает файл в редактор без сохранения прежнего текста. Ошибка чтения или не UTF-8: ничего не меняется, иначе автосохранение затёрло бы файл пустотой или знаками "�".
fn load(p: PathBuf) {
    let read = std::fs::read(&p).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(vec![]) } else { Err(e) }); // нет файла (новое имя в командной строке) - пустая заметка
    let txt = match read.map(String::from_utf8) {
        Ok(Ok(t)) => t,
        r => return error_box(&format!("Не удалось открыть «{}»: {}", p.display(), r.map_or_else(|e| e.to_string(), |_| "файл не в кодировке UTF-8".into()))),
    };
    MTIME.store(mtime(&p), Relaxed);
    *CUR.lock().unwrap() = Some(p);
    send(EM_SETEVENTMASK, 0, 0); // загрузка не должна запускать стилизацию по EN_CHANGE: ниже одна полная
    set_editor_text(txt.trim_start_matches('\u{FEFF}'));
    send(EM_SETMODIFY, 0, 0);
    send(0xCD, 0, 0); // EM_EMPTYUNDOBUFFER: Ctrl+Z не заходит в предыдущую заметку
    *PREV.lock().unwrap() = (vec![], 0, 0, vec![]);
    FOLD.lock().unwrap().clear();
    send(EM_EXSETSEL, 0, [0i32, 0].as_ptr() as isize);
    send(EM_SETEVENTMASK, 0, ENM_EVENTS);
    restyle(true);
    send(EM_SETSCROLLPOS, 0, [0i32, 0].as_ptr() as isize);
    set_title(""); title_sync();
    if SEARCH.load(Relaxed) { find_jump(0, true); } // в результатах поиска: сразу к первому совпадению
}
// Новая заметка в выбранной папке (stem None) или заметка за сегодня в корне: имя уникально, файл создаётся пустым, узел папки перечитывается.
fn create_note(daily: bool) {
    let (h, d) = target_dir();
    let mut t = [0u16; 8]; unsafe { GetLocalTime(&mut t); }
    let p = if daily { d.join(format!("{:04}-{:02}-{:02}.md", t[0], t[1], t[3])) } else { uniq(&d, "Новая заметка", ".md") }; // ежедневная - одно имя на день
    // Шаблон: заголовок и метка времени; у ежедневной ещё день недели и разделы. Существующая ежедневная только открывается.
    let name = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    let day = ["Воскресенье", "Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота"][t[2] as usize % 7];
    let stamp = format!("> `Создано: {:02}.{:02}.{:04}  {:02}:{:02}`\n", t[3], t[1], t[0], t[4], t[5]); // цитата с кодом
    let head = if daily { format!("{stamp}## {name} — {day}\n\n") } else { format!("# {name}\n\n{stamp}\n") };
    let fresh = !p.exists();
    let caret = head.encode_utf16().count(); // у ежедневной - пустая строка под разделом дня, у обычной - конец шаблона
    if fresh && std::fs::write(&p, head + if daily { "\n\n## Задачи\n- [ ] \n\n## Заметки\n- \n\n## Журнал дня\n- \n" } else { "" }).is_err() { return error_box("Не удалось создать заметку."); }
    if fresh { tree_reload(h); }
    tree_select(h, &p);
    if fresh { set_sel(caret, caret); }
    unsafe { SetFocus(RICH.load(Relaxed)); }
}
// Удаление в корзину (с возможностью вернуть): свой вопрос, затем SHFileOperationW FO_DELETE + FOF_ALLOWUNDO | FOF_NOCONFIRMATION. true - удалено.
fn recycle(p: &Path, extra: &[PathBuf]) -> bool {
    let q = format!("Удалить «{}» в корзину?{}", p.file_name().unwrap_or_default().to_string_lossy(), if extra.is_empty() { String::new() } else { format!("\nВместе с вложениями: {}", extra.len()) });
    if unsafe { MessageBoxW(MAIN.load(Relaxed), w(&q).as_ptr(), w("Jot").as_ptr(), 0x24) } != 6 { return false; } // MB_YESNO | MB_ICONQUESTION, IDYES
    trash(std::iter::once(p).chain(extra.iter().map(|e| e.as_path())))
}
// В корзину без своего вопроса; там, где корзины нет (сеть, часть съёмных дисков), Windows предупредит о безвозвратном удалении.
fn trash<'a>(files: impl Iterator<Item = &'a Path>) -> bool {
    let mut from: Vec<u16> = vec![];
    for f in files { from.extend(f.to_string_lossy().encode_utf16()); from.push(0); } // список путей: каждый с нулём, в конце второй
    from.push(0);
    let mut op = ShFileOp { hwnd: MAIN.load(Relaxed), func: 3, from: from.as_ptr(), to: null(), flags: 0x4050, aborted: 0, map: 0, title: null() };
    let r = unsafe { SHFileOperationW(&mut op) };
    r == 0 && op.aborted == 0
}
fn delete_sel() {
    let h = sel_item();
    let Some(p) = (h != 0).then(|| node_path(h)).flatten().filter(|p| Some(p) != ROOT.get()) else { return };
    let ex = if p.is_file() { note_atts(&p) } else { vec![] };
    if !recycle(&p, &ex) { return; }
    if let Some(d) = p.parent().filter(|_| p.extension().is_some()) { let _ = std::fs::remove_dir(d.join(ATT)); } // пустая папка вложений не остаётся
    img_clear();
    tmsg(0x1101, 0, h);
    if CUR.lock().unwrap().as_ref().is_some_and(|c| c.starts_with(&p)) {
        *CUR.lock().unwrap() = None;
        send(EM_SETEVENTMASK, 0, 0); set_editor_text(""); send(EM_SETMODIFY, 0, 0); send(EM_SETEVENTMASK, 0, ENM_EVENTS);
        *PREV.lock().unwrap() = (vec![], 0, 0, vec![]);
        restyle(true); set_title(""); title_sync();
    }
}
// Узел-цель создания: выделенная папка, у выделенного файла - его папка (и обычная, и ежедневная заметки создаются там же).
fn target_dir() -> (isize, PathBuf) {
    let root = ROOT.get().unwrap();
    let (mut h, mut d) = (tmsg(0x110A, 0, 0), root.clone()); // TVGN_ROOT
    let s = sel_item();
    if let Some(p) = (s != 0).then(|| node_path(s)).flatten() { if p.is_dir() { (h, d) = (s, p); } else { (h, d) = (tmsg(0x110A, 3, s), p.parent().unwrap_or(root).to_path_buf()); } } // TVGN_PARENT
    (h, d)
}
fn new_folder() {
    let (h, d) = target_dir();
    let p = uniq(&d, "Новая папка", "");
    if std::fs::create_dir(&p).is_err() { return error_box("Не удалось создать папку."); }
    tree_reload(h);
    tree_select(h, &p);
    unsafe { SetFocus(TREE.load(Relaxed)); }
    tmsg(0x1141, 0, sel_item()); // TVM_EDITLABELW: имя папки сразу вводится на месте
}
// Переименование узла по окончании правки подписи: у файла расширение сохраняется; открытая заметка переезжает на новый путь, у загруженной папки перечитываются дети.
fn tree_rename(h: isize, name: &str) {
    let Some(old) = node_path(h).filter(|p| Some(p) != ROOT.get()) else { return };
    let name = clean_name(name);
    let new = old.with_file_name(if old.is_dir() { name.to_string() } else { format!("{name}.{}", old.extension().unwrap_or_default().to_string_lossy()) });
    if name.is_empty() || new == old || new.exists() && new.to_string_lossy().to_lowercase() != old.to_string_lossy().to_lowercase() { return; }
    if !flush() || std::fs::rename(&old, &new).is_err() { return; }
    let cur = CUR.lock().unwrap().clone();
    if let Some(r) = cur.as_ref().and_then(|c| c.strip_prefix(&old).ok()) { *CUR.lock().unwrap() = Some(if r.as_os_str().is_empty() { new.clone() } else { new.join(r) }); }
    if new.is_file() { relink(&old, &new); }
    let loaded = NODES.lock().unwrap().get_mut(item_param(h)).map_or(false, |n| { n.0 = new.clone(); n.1 });
    let t = w(&name);
    tmsg(0x113F, 0, [0x11isize, h, 0, t.as_ptr() as isize, 0, 0, 0].as_ptr() as isize); // TVM_SETITEMW: TVIF_TEXT | TVIF_HANDLE
    if loaded && new.is_dir() { tree_reload(h); }
    title_sync();
    set_title("");
}
// ----- Перенос и копирование заметок вместе с вложениями -----
// Вложения заметки лежат в "вложенные файлы" рядом с ней и вставлены ссылками ![[имя]] / ![](путь/имя); привязка по имени файла (как в img_find), поэтому перенос = те же имена в папке "вложенные файлы" новой папки.
static DRAGR: AtomicBool = AtomicBool::new(false); // перетаскивание правой кнопкой: при отпускании - меню "Переместить / Копировать"
static DRAGF: AtomicIsize = AtomicIsize::new(0); // перетаскиваемый узел-файл (0 - перетаскивания нет)
static CLIPF: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None); // буфер дерева: файл и "вырезан?"
fn ask(q: &str) -> bool { unsafe { MessageBoxW(MAIN.load(Relaxed), w(q).as_ptr(), w("Jot").as_ptr(), 0x24) == 6 } } // MB_YESNO | MB_ICONQUESTION, IDYES
// Вхождения имени файла n в тексте: как есть и с "%20" вместо пробелов (стандартная запись ссылки в Markdown и Obsidian); перед именем - разделитель ссылки (/ [ ( < | " ' =),
// после - её конец (] ) | > " ' # или пробел перед подписью). Разбор по вхождениям, а не по синтаксису: ловит ![[имя]], ![](путь/имя), <путь с пробелами>, пробелы без экранирования и <img src>.
fn name_spans(txt: &str, n: &str, to: &str) -> Vec<(usize, usize, String)> {
    let mut vs = vec![(n.to_string(), to.to_string())];
    if n.contains(' ') { vs.push((n.replace(' ', "%20"), to.replace(' ', "%20"))); }
    let mut v = vec![];
    for (a, b) in vs {
        for (i, _) in txt.match_indices(&a) {
            let (p, q) = (txt[..i].chars().next_back(), txt[i + a.len()..].chars().next());
            if !a.is_empty() && p.is_none_or(|c| "/\\[(<|\"'=\n\r".contains(c)) && q.is_none_or(|c| "])|>\"'# \n\r".contains(c)) { v.push((i, i + a.len(), b.clone())); }
        }
    }
    v
}
// Имена вложений заметки: файлы папки вложений att, упомянутые в тексте.
fn att_refs(txt: &str, att: &Path) -> Vec<String> {
    std::fs::read_dir(att).into_iter().flatten().flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| !name_spans(txt, n, "").is_empty()).collect()
}
// Ссылки на вложения с переименованными файлами (старое имя -> новое): все вхождения заменяются за один проход (цепочки "a -> a 2 -> a 2 2" невозможны); путь перед именем и "|размер" сохраняются.
fn retarget(txt: &str, map: &[(String, String)]) -> String {
    let mut sp: Vec<_> = map.iter().flat_map(|(o, n)| name_spans(txt, o, n)).collect();
    sp.sort();
    let (mut out, mut at) = (String::new(), 0);
    for (a, b, r) in sp { if a >= at { out += &txt[at..a]; out += &r; at = b; } }
    out + &txt[at..]
}
// Вложения, на которые ссылаются другие заметки той же папки (кроме src): их нельзя ни увозить, ни удалять вместе с заметкой.
fn att_shared(sd: &Path, src: &Path) -> Vec<String> {
    let sa = sd.join(ATT);
    std::fs::read_dir(sd).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != src && p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("txt"))).flat_map(|p| att_refs(&std::fs::read_to_string(&p).unwrap_or_default(), &sa)).collect()
}
// Вложения заметки p, которые уйдут вместе с ней при удалении (общие с соседними заметками остаются).
fn note_atts(p: &Path) -> Vec<PathBuf> {
    let Some(sd) = p.parent() else { return vec![] };
    let (sa, txt) = (sd.join(ATT), String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned());
    let shared = att_shared(sd, p);
    att_refs(&txt, &sa).into_iter().filter(|n| !shared.iter().any(|x| x.eq_ignore_ascii_case(n))).map(|n| sa.join(n)).collect()
}
// Одна заметка в папку to_dir. mv: перенос (занятое имя - подтверждение замены), иначе копия (занятое имя - подтверждение и "имя 2"). Вложения едут следом;
// у занятого имени вложения оно получает инкремент, а ссылки в тексте правятся. При переносе вложение, нужное соседним заметкам старой папки, не удаляется оттуда, а копируется.
fn transfer(src: &Path, to_dir: &Path, mv: bool) -> Option<PathBuf> {
    let (sd, name) = (src.parent()?.to_path_buf(), src.file_name()?.to_string_lossy().into_owned());
    if mv && sd == to_dir { return None; }
    if !flush() { return None; } // на диске должен лежать актуальный текст
    let mut dest = to_dir.join(&name);
    if dest.exists() {
        if mv { if !ask(&format!("В папке уже есть «{name}». Заменить?")) { return None; } }
        else {
            if !ask(&format!("В папке уже есть «{name}». Создать копию?")) { return None; }
            dest = uniq(to_dir, &src.file_stem()?.to_string_lossy(), &src.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy())));
        }
    }
    let fail = || { error_box("Не удалось выполнить операцию."); None };
    let raw = std::fs::read(src).ok()?;
    if mv && dest.exists() && !trash(std::iter::once(dest.as_path())) { return fail(); } // заменяемая заметка уходит в корзину, а не затирается
    let txt = String::from_utf8_lossy(&raw).into_owned();
    let (sa, da) = (sd.join(ATT), to_dir.join(ATT));
    let names = att_refs(&txt, &sa);
    let mut map = vec![];
    if !names.is_empty() {
        if std::fs::create_dir_all(&da).is_err() { return fail(); }
        let shared = if mv { att_shared(&sd, src) } else { vec![] };
        for n in &names {
            let (from, p) = (sa.join(n), Path::new(n));
            let to = if da.join(n).exists() { uniq(&da, &p.file_stem().unwrap_or_default().to_string_lossy(), &p.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()))) } else { da.join(n) };
            let keep = !mv || shared.iter().any(|x| x.eq_ignore_ascii_case(n));
            let ok = std::fs::copy(&from, &to).is_ok() && (keep || std::fs::remove_file(&from).is_ok());
            if !ok { return fail(); }
            let nn = to.file_name()?.to_string_lossy().into_owned();
            if nn != *n { map.push((n.clone(), nn)); }
        }
    }
    let out = if map.is_empty() || std::str::from_utf8(&raw).is_err() { raw } else { retarget(&txt, &map).into_bytes() };
    let done = write_atomic(&dest, &out).is_ok();
    if !done || mv && std::fs::remove_file(src).is_err() { return fail(); }
    if mv { let _ = std::fs::remove_dir(&sa); } // пустая папка вложений не остаётся (непустая не удаляется)
    Some(dest)
}
// transfer + обновление дерева: перечитываются затронутые папки, новый файл выбирается (и открывается); открытая заметка, которую заменили или перенесли, перечитывается с диска.
fn tree_transfer(src: PathBuf, to: PathBuf, mv: bool) {
    let Some(dest) = transfer(&src, &to, mv) else { return };
    if CUR.lock().unwrap().as_ref().is_some_and(|c| *c == src || *c == dest) { *CUR.lock().unwrap() = None; }
    let (root, rp) = (tmsg(0x110A, 0, 0), ROOT.get().unwrap());
    for d in if mv { vec![src.parent().unwrap_or(rp).to_path_buf(), to] } else { vec![to] } {
        let h = if d == *rp { root } else { find_item(root, &d) };
        if h != 0 { tree_reload(h); }
    }
    let h = find_item(root, &dest);
    if h != 0 { tmsg(0x110B, 9, h); }
    if CUR.lock().unwrap().is_none() { open_file(dest); }
    title_sync();
}
// Вставка из буфера дерева в папку dir: вырезанное переносится (буфер очищается), скопированное копируется.
fn tree_paste(dir: PathBuf) {
    let c = CLIPF.lock().unwrap().clone();
    let Some((p, cut)) = c else { return };
    if !p.is_file() { *CLIPF.lock().unwrap() = None; return; }
    if cut { *CLIPF.lock().unwrap() = None; }
    tree_transfer(p, dir, cut);
}
fn tree_copy(cut: bool) { if let Some(p) = node_path(sel_item()).filter(|p| p.is_file()) { *CLIPF.lock().unwrap() = Some((p, cut)); } }
// Перетаскивание файла на папку: цель под курсором подсвечивается (TVGN_DROPHILITE = 8), отпускание кнопки переносит файл.
fn drag_target() -> isize {
    let (mut c, t) = ([0i32; 2], TREE.load(Relaxed));
    unsafe { GetCursorPos(&mut c); ScreenToClient(t, &mut c); }
    let it = tmsg(0x1111, 0, [(c[1] as isize) << 32 | c[0] as u32 as isize, 0, 0].as_mut_ptr() as isize); // TVM_HITTEST
    if it != 0 && node_path(it).is_some_and(|p| p.is_dir()) { it } else { 0 }
}
fn drag_hover() { let it = drag_target(); if tmsg(0x110A, 8, 0) != it { tmsg(0x110B, 8, it); } }
fn drag_drop() {
    let (src, it) = (DRAGF.swap(0, Relaxed), drag_target());
    unsafe { ReleaseCapture(); }
    let mv = if DRAGR.load(Relaxed) && it != 0 { unsafe { // как в Проводнике: правая кнопка - меню выбора действия, подсветка папки остаётся на время меню
        let (mn, mut c) = (CreatePopupMenu(), [0i32; 2]);
        for (id, tx) in [(1, "Переместить сюда"), (2, "Копировать сюда"), (0, ""), (3, "Отмена")] { AppendMenuW(mn, if id == 0 { 0x800 } else { 0 }, id, w(tx).as_ptr()); }
        GetCursorPos(&mut c);
        let r = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, MAIN.load(Relaxed), null());
        DestroyMenu(mn);
        match r { 1 => Some(true), 2 => Some(false), _ => None }
    } } else { Some(true) };
    tmsg(0x110B, 8, 0);
    if let (Some(mv), Some(s), Some(d)) = (mv, node_path(src), (it != 0).then(|| node_path(it)).flatten()) { if s.is_file() { tree_transfer(s, d, mv); } }
}
// Меню дерева по ПКМ: узел под курсором выделяется, как в Проводнике; пункты без цели (корень) недоступны.
fn tree_menu() {
    let (mut c, t) = ([0i32; 2], TREE.load(Relaxed));
    unsafe { GetCursorPos(&mut c); }
    let mut p = c;
    unsafe { ScreenToClient(t, &mut p); }
    let mut ht = [(p[1] as isize) << 32 | p[0] as u32 as isize, 0, 0]; // TVHITTESTINFO: POINT, flags, hItem
    let it = tmsg(0x1111, 0, ht.as_mut_ptr() as isize); // TVM_HITTEST
    if it != 0 { tmsg(0x110B, 9, it); }
    let s = sel_item();
    let path = (s != 0).then(|| node_path(s)).flatten();
    let tgt = path.as_ref().is_some_and(|p| Some(p) != ROOT.get());
    let file = path.as_ref().is_some_and(|p| p.is_file());
    let items = [(1, "Новая заметка здесь", true), (2, "Новая папка здесь", true), (0, "", true), (7, "Вырезать", file), (8, "Копировать", file), (9, "Вставить", CLIPF.lock().unwrap().is_some()), (0, "", true), (3, "Переименовать (F2)", tgt), (4, "Удалить", tgt), (0, "", true), (5, "Показать в Проводнике", path.is_some()), (6, "Обновить дерево", true)];
    unsafe {
        let mn = CreatePopupMenu();
        for (id, tx, on) in items { AppendMenuW(mn, if id == 0 { 0x800 } else if on { 0 } else { 1 }, id, w(tx).as_ptr()); } // MF_SEPARATOR / MF_GRAYED
        let r = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, MAIN.load(Relaxed), null());
        DestroyMenu(mn);
        match r {
            1 => create_note(false),
            2 => new_folder(),
            3 => { SetFocus(t); tmsg(0x1141, 0, s); }
            4 => delete_sel(),
            5 => if let Some(p) = path { let a = if p.is_dir() { format!("\"{}\"", p.display()) } else { format!("/select,\"{}\"", p.display()) }; ShellExecuteW(0, w("open").as_ptr(), w("explorer.exe").as_ptr(), w(&a).as_ptr(), null(), 1); },
            7 | 8 => tree_copy(r == 7),
            9 => tree_paste(target_dir().1),
            6 => { tree_reset(); let cur = CUR.lock().unwrap().clone(); if let Some(p) = cur { tree_select(tmsg(0x110A, 0, 0), &p); } } // замок отпущен до tree_select: тот может вызвать open_file
            _ => {}
        }
    }
}
// ----- Команды панели и горячих клавиш -----
fn sel_range() -> (usize, usize) { let s = sel(); (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize) }
fn set_sel(a: usize, b: usize) { send(EM_EXSETSEL, 0, [a as i32, b as i32].as_ptr() as isize); }
// Разметка вокруг выделения: повторное нажатие на уже обёрнутом тексте снимает маркеры; без выделения ставит пару и каретку между ними.
fn wrap_sel(a: &str, b: &str) {
    let ((lo, hi), t) = (sel_range(), get_editor_text());
    let (a16, b16): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
    let (al, bl, hi) = (a16.len(), b16.len(), hi.min(t.len()));
    let inner = String::from_utf16_lossy(&t[lo..hi]);
    let stars = |it: &mut dyn Iterator<Item = &u16>| it.take_while(|&&c| c == 42).count();
    let n = stars(&mut t[..lo].iter().rev()).min(stars(&mut t[hi..].iter())); // "*" - курсив только при нечётном числе звёздочек: "**" - это жирный
    if lo >= al && hi + bl <= t.len() && t[lo - al..lo] == a16[..] && t[hi..hi + bl] == b16[..] && (a != "*" || n % 2 == 1) {
        set_sel(lo - al, hi + bl);
        insert(&inner);
        set_sel(lo - al, hi - al);
    } else { insert(&format!("{a}{inner}{b}")); set_sel(lo + al, hi + al); }
}
// Ссылка: выделенный текст становится названием, адрес берётся из буфера, если там один http(s)-адрес.
fn link_cmd() {
    let ((lo, hi), t) = (sel_range(), get_editor_text());
    let url = clip_u16(13).map(|u| u.trim().to_string()).filter(|u| u.starts_with("http") && !u.contains(char::is_whitespace)).unwrap_or_default();
    let name = String::from_utf16_lossy(&t[lo..hi.min(t.len())]);
    insert(&format!("[{name}]({url})"));
    let n = name.encode_utf16().count();
    let c = lo + n + 3 + if url.is_empty() { 0 } else { url.encode_utf16().count() };
    set_sel(c - (!url.is_empty()) as usize * url.encode_utf16().count(), c);
}
// Справка: отдельное окно с RichEdit только для чтения, текст - RTF из таблицы (заголовки "#", клавиша -> описание); цвета берутся из темы.
static HELPW: AtomicIsize = AtomicIsize::new(0); static HELPR: AtomicIsize = AtomicIsize::new(0); // окно справки и RichEdit в нём
fn help() {
    const H: &[(&str, &str)] = &[
        ("#", "Файлы и окно"), ("Ctrl+N", "новая заметка в выбранной папке"), ("Ctrl+S", "сохранить (заметка сохраняется и сама)"), ("Ctrl+F", "поиск по именам и тексту"), ("Ctrl+.", "показать / скрыть дерево"), ("Ctrl+T", "тема день / ночь"), ("Ctrl+Q", "выход"), ("Del", "в дереве: удалить в корзину"),
        ("#", "Форматирование"), ("Ctrl+B / I / U", "жирный, курсив, подчёркнутый"), ("Ctrl+K", "ссылка"), ("Ctrl+Z / Y", "отмена и возврат"), ("Shift+Enter", "перенос строки внутри ячейки таблицы"),
        ("#", "Окно"), ("Крестик", "в мини-режим: значок на краю экрана, клик разворачивает, правая кнопка - меню"), ("Значок слева", "от заголовка: свернуть и развернуть раздел"), ("Поле над текстом", "имя файла; Enter или уход фокуса переименовывает, Esc отменяет"), ("ПКМ в дереве", "заметка и папка здесь, переименовать (F2), удалить, показать в Проводнике"),
        ("#", "Разметка Markdown"), ("# ## ###", "заголовки"), ("**текст**", "жирный"), ("*текст*", "курсив"), ("~~текст~~", "зачёркнутый"), ("==текст==", "выделение"), ("`код`", "код в строке; ``` - блок кода с кнопкой копирования"), ("> текст", "цитата; > [!note] - выноска (tip, warning, danger)"), ("- [ ]", "задача, клик по квадрату отмечает"), ("| a | b |", "таблица, правая кнопка - строки и столбцы"), ("\\(a_1\\)", "формула"), ("[текст](адрес)", "ссылка; Ctrl+клик открывает в браузере"),
    ];
    if HELPW.load(Relaxed) != 0 && unsafe { IsWindow(HELPW.load(Relaxed)) } != 0 { unsafe { SetFocus(HELPR.load(Relaxed)); } return; }
    let (c, esc) = (|c: u32| format!("\\red{}\\green{}\\blue{}", c & 255, c >> 8 & 255, c >> 16 & 255), |t: &str| t.chars().map(|ch| if ch.is_ascii() && !"\\{}".contains(ch) { ch.to_string() } else { format!("\\u{}?", ch as u32 as i16) }).collect::<String>());
    let mut b = format!("{{\\rtf1\\ansi\\deff0{{\\fonttbl{{\\f0 {UI};}}{{\\f1 Consolas;}}}}{{\\colortbl;{};{};{};}}\\f0\\fs22\\cf1\\li200\\tx2600 ", c(th(1)), c(th(4)), c(th(5)));
    for (k, d) in H {
        if *k == "#" { b += &format!("\\par\\fs28\\b\\cf2 {}\\b0\\cf1\\fs22\\par", esc(d)); } else { b += &format!("\\f1\\cf3 {}\\f0\\cf1\\tab {}\\par", esc(k), esc(d)); }
    }
    b.push('}');
    let b = [b.as_bytes(), &[0]].concat();
    unsafe {
        // Окно-хозяин с заголовком и RichEdit внутри: у самого RichEdit бит 0x400000 (часть WS_CAPTION) означает ES_VERTICAL - текст шёл вертикально.
        let (m, sz) = (MAIN.load(Relaxed), (px(MAIN.load(Relaxed), 640), px(MAIN.load(Relaxed), 620)));
        let host = CreateWindowExW(0, w("JotHelp").as_ptr(), w("Справка").as_ptr(), 0x10C8_0000, i32::MIN, i32::MIN, sz.0, sz.1, m, 0, GetModuleHandleW(null()), null_mut()); // VISIBLE | CAPTION | SYSMENU
        if host == 0 { return; }
        let mut rc = [0i32; 4];
        GetClientRect(host, &mut rc);
        let h = CreateWindowExW(0, w("RICHEDIT50W").as_ptr(), null(), 0x5020_0000 | 4 | 0x800 | 0x1000, 0, 0, rc[2], rc[3], host, 0, GetModuleHandleW(null()), null_mut()); // CHILD | VISIBLE | VSCROLL | MULTILINE | READONLY | WANTRETURN
        HELPW.store(host, Relaxed); HELPR.store(h, Relaxed);
        SendMessageW(h, EM_SETBKGNDCOLOR, 0, th(0) as isize);
        SendMessageW(h, 0xD3, 3, 20 | 20 << 16); // EM_SETMARGINS
        SendMessageW(h, 0x461, &[0u32, 0] as *const u32 as usize, b.as_ptr() as isize); // EM_SETTEXTEX: текст, начинающийся с {\rtf, читается как RTF
        SetWindowTheme(h, w(if DARK.load(Relaxed) { "DarkMode_Explorer" } else { "Explorer" }).as_ptr(), null());
        SetFocus(h);
    }
}
fn theme() {
    DARK.fetch_xor(true, Relaxed);
    send(0xB, 0, 0); // WM_SETREDRAW off: старый чёрный текст не мелькает до перекраски
    send(EM_SETBKGNDCOLOR, 0, th(0) as isize);
    if DOC.load(Relaxed) != 0 { build_templates(); }
    apply_theme();
    restyle(true);
    send(0xB, 1, 0); unsafe { InvalidateRect(RICH.load(Relaxed), null(), 1); }
}
// Подсказка с адресом ссылки под курсором: один инструмент на весь редактор, текст запрашивается при показе (TTN_GETDISPINFOW -> tip_text); пустой текст подсказку не показывает.
fn link_tip(main: isize, rich: isize) {
    unsafe {
        let tt = CreateWindowExW(8, w("tooltips_class32").as_ptr(), null(), 0x8000_0003, 0, 0, 0, 0, main, 0, 0, null_mut());
        SendMessageW(tt, 0x418, 0, px(main, 480) as isize); // TTM_SETMAXTIPWIDTH
        let ti = TipInfo { cb: size_of::<TipInfo>() as u32, flags: 0x11, hwnd: main, id: rich as usize, rc: [0; 4], inst: 0, text: -1isize as *const u16, param: 0, res: 0 }; // TTF_IDISHWND | TTF_SUBCLASS, LPSTR_TEXTCALLBACK
        SendMessageW(tt, 0x432, 0, &ti as *const TipInfo as isize); // TTM_ADDTOOLW
        LTIP.store(tt, Relaxed);
    }
}
fn tip_text(lp: isize) {
    let (mut c, h) = ([0i32; 2], RICH.load(Relaxed));
    unsafe { GetCursorPos(&mut c); ScreenToClient(h, &mut c); }
    let mut t = TIP.lock().unwrap();
    *t = link_at(h, c).map_or(vec![0], |u| w(&u));
    unsafe { *(lp as *mut isize).add(3) = t.as_ptr() as isize; } // NMTTDISPINFOW.lpszText: сразу после NMHDR (24 байта)
}
// ===== Мини-режим: значок вместо окна. Клик - развернуть, правая кнопка - меню, протяжка - перенос; у края монитора значок наполовину спрятан и выезжает под курсором =====
// Положение значка и прямоугольник окна живут только в сеансе (P4). Окно разворачивается на том мониторе, где лежит значок, с тем же смещением и размером.
static MINI: AtomicIsize = AtomicIsize::new(0); static QUIT: AtomicBool = AtomicBool::new(false); static MINION: AtomicBool = AtomicBool::new(false); static MENUON: AtomicBool = AtomicBool::new(false); static MEDGE: AtomicUsize = AtomicUsize::new(2); // край: 0 лево, 1 право, 2 верх, 3 низ
static NORM: Mutex<[i32; 4]> = Mutex::new([0; 4]); static MPOS: Mutex<Option<[i32; 2]>> = Mutex::new(None); static MDRAG: Mutex<Option<([i32; 2], [i32; 2], bool)>> = Mutex::new(None);
fn wrect(h: isize) -> [i32; 4] { let mut r = [0i32; 4]; unsafe { GetWindowRect(h, &mut r); } r }
fn mon(pt: [i32; 2], mode: u32) -> isize { unsafe { MonitorFromPoint((pt[1] as i64) << 32 | pt[0] as u32 as i64, mode) } } // POINT по значению - одним 64-битным регистром
fn work(pt: [i32; 2], primary: bool) -> [i32; 4] { // рабочая область монитора под точкой (или основного)
    let mut mi = [0i32; 10]; mi[0] = 40; // MONITORINFO: cbSize, rcMonitor, rcWork, dwFlags
    unsafe { GetMonitorInfoW(mon(pt, if primary { 1 } else { 2 }), &mut mi); } // DEFAULTTOPRIMARY / DEFAULTTONEAREST
    [mi[5], mi[6], mi[7], mi[8]]
}
// Спрятанное положение: половина значка за краем. Если за этим краем лежит другой монитор, значок бы просвечивал на нём - тогда не прячем.
fn mini_hidden(p: [i32; 2], sz: i32) -> [i32; 2] {
    let d = [[-1, 0], [1, 0], [0, -1], [0, 1]][MEDGE.load(Relaxed)];
    if mon([p[0] + sz / 2 + d[0] * sz * 3 / 4, p[1] + sz / 2 + d[1] * sz * 3 / 4], 0) != 0 { return p; } // DEFAULTTONULL
    [p[0] + d[0] * sz / 2, p[1] + d[1] * sz / 2]
}
// Окно со слоем прозрачности (UpdateLayeredWindow): углы сглаживаются по покрытию пикселя; у региона (SetWindowRgn) края были бы ступенчатыми.
// GDI не пишет альфа-канал, поэтому глиф рисуется на уже закрашенной подложке, а альфа и умножение цвета на неё считаются после.
// Плашка значка: скруглённый квадрат цвета акцента с глифом QuickNote E70B (глиф не проверен глазами). DIB 32 бита с альфой: premul - цвет умножен на альфу (слой окна), иначе обычный ARGB (HICON).
fn badge(sz: i32, premul: bool) -> isize {
    unsafe {
        let (sdc, bi) = (GetDC(0), [40, sz, -sz, 1 | 32 << 16, 0, 0, 0, 0, 0, 0]);
        let (dc, mut bits) = (CreateCompatibleDC(sdc), null_mut::<u32>());
        let bm = CreateDIBSection(dc, bi.as_ptr(), 0, &mut bits, 0, 0);
        let o = SelectObject(dc, bm);
        let (pxs, c, hs, r) = (std::slice::from_raw_parts_mut(bits, (sz * sz) as usize), th(5) as u32, sz as f32 / 2.0, sz as f32 * 0.3);
        pxs.fill((c & 255) << 16 | (c >> 8 & 255) << 8 | (c >> 16 & 255));
        let f = CreateFontW(-(sz / 2), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe MDL2 Assets").as_ptr());
        SelectObject(dc, f); SetBkMode(dc, 1); SetTextColor(dc, 0xFFFFFF);
        let mut z = [0i32; 2];
        GetTextExtentPoint32W(dc, &0xE70Bu16, 1, &mut z);
        TextOutW(dc, (sz - z[0]) / 2, (sz - z[1]) / 2, &0xE70Bu16, 1);
        for (i, p) in pxs.iter_mut().enumerate() {
            let (x, y) = ((i as i32 % sz) as f32 + 0.5 - hs, (i as i32 / sz) as f32 + 0.5 - hs);
            let (dx, dy) = ((x.abs() - (hs - r)).max(0.0), (y.abs() - (hs - r)).max(0.0));
            let a = ((r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) * 255.0) as u32;
            *p = if premul { a << 24 | (((*p >> 16 & 255) * a / 255) << 16) | (((*p >> 8 & 255) * a / 255) << 8) | ((*p & 255) * a / 255) } else { a << 24 | *p & 0xFF_FFFF };
        }
        SelectObject(dc, o); DeleteObject(f); DeleteDC(dc); ReleaseDC(0, sdc);
        bm
    }
}
fn mini_draw(h: isize, sz: i32) {
    unsafe {
        let (sdc, bm) = (GetDC(0), badge(sz, true));
        let dc = CreateCompatibleDC(sdc);
        let o = SelectObject(dc, bm);
        UpdateLayeredWindow(h, 0, null(), &[sz, sz], dc, &[0, 0], 0, &0x01FF_0000, 2); // ULW_ALPHA; BLENDFUNCTION: AC_SRC_OVER, 255, AC_SRC_ALPHA
        SelectObject(dc, o); DeleteObject(bm); DeleteDC(dc); ReleaseDC(0, sdc);
    }
}
// Значок окна и панели задач - та же плашка, нарисованная кодом: ни ресурса в exe, ни файла рядом. shortcut: значок файла exe в Проводнике так не задать (нужен ресурс).
fn set_icons(h: isize) {
    for (big, sz) in [(1usize, px(h, 32)), (0, px(h, 16))] {
        unsafe {
            let (c, m) = (badge(sz, false), CreateBitmap(sz, sz, 1, 1, [0u8; 2048].as_ptr() as *const c_void)); // маска пустая: форму задаёт альфа цветного битмапа
            SendMessageW(h, 0x80, big, CreateIconIndirect(&[1, 0, m, c])); // WM_SETICON; ICONINFO x64: fIcon, xHotspot, yHotspot, hbmMask, hbmColor
            DeleteObject(c); DeleteObject(m);
        }
    }
}
fn go_mini() {
    if MINION.swap(true, Relaxed) { return; }
    let m = MAIN.load(Relaxed);
    flush();
    *NORM.lock().unwrap() = wrect(m);
    let sz = px(m, 56);
    let first = MPOS.lock().unwrap().is_none();
    if first { let a = work([0, 0], true); *MPOS.lock().unwrap() = Some([a[2] - sz, (a[1] + a[3]) / 2 - sz / 2]); MEDGE.store(1, Relaxed); } // в первый раз - по центру справа основного монитора
    let p = MPOS.lock().unwrap().unwrap();
    unsafe {
        if MINI.load(Relaxed) == 0 { MINI.store(CreateWindowExW(0x0808_0088, w("JotMini").as_ptr(), null(), 0x8000_0000, p[0], p[1], sz, sz, 0, 0, GetModuleHandleW(null()), null_mut()), Relaxed); } // LAYERED | TOOLWINDOW (нет кнопки на панели задач) | TOPMOST | NOACTIVATE
        let h = MINI.load(Relaxed);
        mini_draw(h, sz);
        let q = mini_hidden(p, sz);
        SetWindowPos(h, -1, q[0], q[1], sz, sz, 0x50); // HWND_TOPMOST; SWP_NOACTIVATE | SWP_SHOWWINDOW
        SetTimer(h, 1, 30, 0);
        ShowWindow(m, 0); KillTimer(m, 3);
        tmsg(0x1101, 0, -0x10000); NODES.lock().unwrap().clear(); // дерево пустеет: память возвращается
        K32EmptyWorkingSet(GetCurrentProcess());
    }
}
fn leave_mini() {
    let (m, h, n, p, sz) = (MAIN.load(Relaxed), MINI.load(Relaxed), *NORM.lock().unwrap(), MPOS.lock().unwrap().unwrap_or([0, 0]), px(MAIN.load(Relaxed), 56));
    let (wt, wo) = (work([p[0] + sz / 2, p[1] + sz / 2], false), work([(n[0] + n[2]) / 2, (n[1] + n[3]) / 2], false));
    let (ww, wh) = ((n[2] - n[0]).min(wt[2] - wt[0]), (n[3] - n[1]).min(wt[3] - wt[1]));
    let (x, y) = ((n[0] - wo[0] + wt[0]).clamp(wt[0], wt[2] - ww), (n[1] - wo[1] + wt[1]).clamp(wt[1], wt[3] - wh));
    unsafe {
        KillTimer(h, 1);
        SetWindowPos(m, 0, x, y, ww, wh, 0x4); // NOZORDER
        ShowWindow(m, 5); ShowWindow(h, 0); SetForegroundWindow(m);
        SetTimer(m, 3, 530, 0);
    }
    MINION.store(false, Relaxed);
    tree_reset();
    let cur = CUR.lock().unwrap().clone(); // замок отпущен до tree_select: тот вызывает open_file, которому нужен тот же замок (из-за этого окно зависало)
    if let Some(p) = cur { tree_select(tmsg(0x110A, 0, 0), &p); }
    layout();
    unsafe { SetFocus(RICH.load(Relaxed)); }
}
fn quit() -> bool {
    if !flush() && !ask("Заметка не сохранена. Всё равно закрыть программу?") { return false; }
    QUIT.store(true, Relaxed);
    unsafe { DestroyWindow(MAIN.load(Relaxed)); }
    true
}
// Прилипание: значок остаётся внутри рабочей области своего монитора и прижимается к ближайшему краю; дальше таймер прячет его наполовину.
fn snap(h: isize) {
    let r = wrect(h);
    let (a, sz) = (work([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2], false), r[2] - r[0]);
    let (mut x, mut y) = (r[0].clamp(a[0], a[2] - sz), r[1].clamp(a[1], a[3] - sz));
    let d = [x - a[0], a[2] - sz - x, y - a[1], a[3] - sz - y];
    let e = d.iter().enumerate().min_by_key(|e| e.1).unwrap().0;
    match e { 0 => x = a[0], 1 => x = a[2] - sz, 2 => y = a[1], _ => y = a[3] - sz }
    MEDGE.store(e, Relaxed);
    *MPOS.lock().unwrap() = Some([x, y]);
}
unsafe extern "system" fn mini_proc(h: isize, m: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match m {
            0x113 => { // WM_TIMER: под курсором значок выезжает, без курсора уезжает за край (шагом в треть оставшегося пути)
                if MDRAG.lock().unwrap().is_none() && !MENUON.load(Relaxed) {
                    let (r, mut c, full) = (wrect(h), [0i32; 2], MPOS.lock().unwrap().unwrap_or([0, 0]));
                    GetCursorPos(&mut c);
                    let q = if (r[0]..r[2]).contains(&c[0]) && (r[1]..r[3]).contains(&c[1]) { full } else { mini_hidden(full, r[2] - r[0]) };
                    let st = |a: i32, b: i32| a + (b - a) / 3 + (b - a).signum();
                    if [r[0], r[1]] != q { SetWindowPos(h, 0, if r[0] == q[0] { q[0] } else { st(r[0], q[0]) }, if r[1] == q[1] { q[1] } else { st(r[1], q[1]) }, 0, 0, 0x15); } // NOSIZE | NOZORDER | NOACTIVATE
                }
                0
            }
            0x201 => { let mut c = [0i32; 2]; GetCursorPos(&mut c); let r = wrect(h); *MDRAG.lock().unwrap() = Some((c, [r[0], r[1]], false)); SetCapture(h); 0 }
            0x200 => { // протяжка: после порога в 4 px это перенос, а не клик
                let d = *MDRAG.lock().unwrap();
                if let Some((s, o, mut mv)) = d {
                    let mut c = [0i32; 2]; GetCursorPos(&mut c);
                    mv |= (c[0] - s[0]).abs() > 4 || (c[1] - s[1]).abs() > 4;
                    *MDRAG.lock().unwrap() = Some((s, o, mv));
                    if mv { SetWindowPos(h, 0, o[0] + c[0] - s[0], o[1] + c[1] - s[1], 0, 0, 0x15); }
                }
                0
            }
            0x202 => { ReleaseCapture(); let d = MDRAG.lock().unwrap().take(); match d { Some((_, _, true)) => snap(h), Some(_) => leave_mini(), None => {} } 0 }
            0x205 => { // WM_RBUTTONUP: меню
                let (mn, mut c) = (CreatePopupMenu(), [0i32; 2]);
                GetCursorPos(&mut c);
                AppendMenuW(mn, 0, 1, w("Развернуть").as_ptr()); AppendMenuW(mn, 0, 2, w("Закрыть программу").as_ptr());
                SetForegroundWindow(h); // иначе меню не закрывается щелчком мимо
                MENUON.store(true, Relaxed); // пока меню открыто, значок не уезжает из-под него
                let id = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, h, null()); // TPM_RETURNCMD | TPM_RIGHTBUTTON
                MENUON.store(false, Relaxed);
                DestroyMenu(mn);
                match id { 1 => leave_mini(), 2 => { quit(); } _ => {} }
                0
            }
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
unsafe extern "system" fn browse_cb(h: isize, m: u32, _lp: isize, d: isize) -> i32 { if m == 1 { unsafe { SendMessageW(h, 0x467, 1, d); } } 0 } // BFFM_INITIALIZED -> BFFM_SETSELECTIONW(TRUE, path)
fn command(id: usize) {
    match id {
        18 => { SBOFF.fetch_xor(true, Relaxed); layout(); } // Ctrl+. или кнопка: показать/скрыть дерево
        1 => { // новый корень: заметка сохраняется, окно запускается заново с папкой в аргументе (корень задаётся один раз на процесс)
            let mut name = [0u16; 260];
            let ttl = w("Папка заметок");
            let cur = w(&ROOT.get().unwrap().to_string_lossy()); // BFFM_INITIALIZED выделит и раскроет текущий корень
            let bi = [MAIN.load(Relaxed) as usize, 0, name.as_mut_ptr() as usize, ttl.as_ptr() as usize, 1, browse_cb as *const () as usize, cur.as_ptr() as usize, 0]; // BROWSEINFOW; BIF_RETURNONLYFSDIRS
            unsafe {
                let pidl = SHBrowseForFolderW(&bi);
                if pidl != 0 && SHGetPathFromIDListW(pidl, name.as_mut_ptr()) != 0 {
                    let d = String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0).unwrap_or(260)]);
                    if d.to_lowercase() != ROOT.get().unwrap().to_string_lossy().to_lowercase() && quit() { let _ = std::process::Command::new(std::env::current_exe().unwrap_or_default()).arg(d).spawn(); } // окно уже уничтожено: новый процесс не спросит про второй экземпляр
                }
            }
        }
        2 => create_note(false), 3 => create_note(true), 4 => delete_sel(),
        5 => { READ.fetch_xor(true, Relaxed); restyle(true); }
        6 | 7 => { BASE.store((base_pt() + if id == 6 { 1.0 } else { -1.0 }).clamp(8.0, 28.0).to_bits(), Relaxed); if DOC.load(Relaxed) != 0 { build_templates(); } restyle(true); }
        8 => wrap_sel("**", "**"), 9 => wrap_sel("*", "*"), 10 => wrap_sel("<u>", "</u>"), 11 => wrap_sel("~~", "~~"), 12 => wrap_sel("`", "`"), 13 => wrap_sel("==", "=="), 14 => link_cmd(),
        15 => theme(), 16 => help(),
        17 => { let p = !PIN.fetch_xor(true, Relaxed); unsafe { SetWindowPos(MAIN.load(Relaxed), if p { -1 } else { -2 }, 0, 0, 0, 0, 0x13); } } // HWND_TOPMOST / NOTOPMOST; NOSIZE | NOMOVE | NOACTIVATE
        19 if !SEARCH.load(Relaxed) => { SEARCH.store(true, Relaxed); layout(); unsafe { SetFocus(FIND.load(Relaxed)); SendMessageW(FIND.load(Relaxed), 0xB1, 0, -1); } if !query().is_empty() { find_changed(); } } // EM_SETSEL(всё)
        19 | 20 => { // закрыть поиск: дерево папок возвращается
            unsafe { SetWindowTextW(FIND.load(Relaxed), w("").as_ptr()); KillTimer(MAIN.load(Relaxed), 4); SetFocus(RICH.load(Relaxed)); }
            SEARCH.store(false, Relaxed); layout(); tree_reset();
        }
        21 => new_table(),
        23 => checklist(),
        22 => go_mini(),
        _ => {}
    }
    unsafe { InvalidateRect(BAR.load(Relaxed), null(), 0); }
}
fn fold(c: u16) -> u16 { char::from_u32(c as u32).and_then(|ch| ch.to_lowercase().next()).map_or(c, |l| l as u32 as u16) } // без учёта регистра, для кириллицы тоже
fn query() -> Vec<u16> { let mut b = [0u16; 256]; let n = unsafe { GetWindowTextW(FIND.load(Relaxed), b.as_mut_ptr(), 256) }.max(0) as usize; b[..n].iter().map(|&c| fold(c)).collect() }
// Переход к совпадению в открытой заметке: step 0 с from_caret - первое от каретки (при наборе запроса), иначе соседнее по кругу. Совпадение выделяется и ставится примерно в середину окна.
fn find_jump(step: i32, from_caret: bool) {
    let (q, t) = (query(), get_editor_text().into_iter().map(fold).collect::<Vec<_>>());
    let mut m = vec![];
    if !q.is_empty() { let mut i = 0; while i + q.len() <= t.len() { if t[i..i + q.len()] == q[..] { m.push(i); i += q.len(); } else { i += 1; } } }
    NOMATCH.store(!q.is_empty() && m.is_empty(), Relaxed);
    if m.is_empty() { unsafe { SetWindowTextW(SRCH[0].load(Relaxed), w(if q.is_empty() { "" } else { "Нет совпадений" }).as_ptr()); } return; }
    let c = sel()[0].max(0) as usize;
    let k = if from_caret { m.iter().position(|&p| p >= c).unwrap_or(0) } else { (CURM.load(Relaxed) as i32 + step).rem_euclid(m.len() as i32) as usize };
    CURM.store(k, Relaxed);
    unsafe { SetWindowTextW(SRCH[0].load(Relaxed), w(&format!("{} из {}", k + 1, m.len())).as_ptr()); }
    set_sel(m[k], m[k] + q.len());
    let (mut rc, mut top) = ([0i32; 4], [0i32; 2]);
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
    top[1] = (top[1] + pos(m[k]).1 - rc[3] / 2).max(0);
    send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize);
}
fn find_changed() {
    if !SEARCH.load(Relaxed) { return; }
    let q = String::from_utf16_lossy(&query());
    if q.trim().is_empty() { tree_reset(); } else { tree_search(q.trim()); }
    find_jump(0, true);
}
// Стили Common Controls v6 (тема дерева, подсказки, заглушка в поле поиска) без ресурсов и build.rs: манифест во временном файле + контекст активации.
fn visual_styles() {
    let m = std::env::temp_dir().join(format!("jot-{}.manifest", std::process::id()));
    let xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency></assembly>"#;
    unsafe {
        if std::fs::write(&m, xml).is_ok() {
            let p = w(&m.to_string_lossy());
            let h = CreateActCtxW(&[56, p.as_ptr() as usize, 0, 0, 0, 0, 0]); // ACTCTXW x64: cbSize, dwFlags, lpSource, ...
            if h != -1 { let mut ck = 0usize; ActivateActCtx(h, &mut ck); }
            let _ = std::fs::remove_file(&m); // контекст уже собран: файл не нужен и не остаётся в %TEMP%
        }
        InitCommonControlsEx(&[8, 0x02 | 0x04]); // ICC_TREEVIEW_CLASSES | ICC_BAR_CLASSES
    }
}
// Щель между деревом и редактором (5 px), за которую тянут разделитель.
fn in_gap(m: isize, p: [i32; 2]) -> bool { let sb = if SBOFF.load(Relaxed) { 0 } else { px(m, SBW.load(Relaxed)) }; sb > 0 && p[0] >= sb && p[0] < sb + px(m, 5) && p[1] >= px(m, 34) }
unsafe extern "system" fn wnd_proc(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize {
    let rich = RICH.load(Relaxed);
    unsafe {
        match msg {
            WM_CREATE => {
                MAIN.store(hwnd, Relaxed);
                let r = CreateWindowExW(0, w("RICHEDIT50W").as_ptr(), null(), WS_CHILD_RICH | 0x0400_0000, 0, 0, 0, 0, hwnd, 1, GetModuleHandleW(null()), null_mut());
                if r == 0 { error_box("Не удалось создать RichEdit (Msftedit.dll)."); return -1; }
                RICH.store(r, Relaxed);
                OLD_RICH.store(SetWindowLongPtrW(r, -4, rich_proc as *const () as isize), Relaxed); // GWLP_WNDPROC = -4
                RevokeDragDrop(r); DragAcceptFiles(r, 1); // shortcut: перетаскивание текста внутри редактора и из других программ отключено ради файлов
                send(EM_SETMARGINS, 1, 14); // EC_LEFTMARGIN: место слева под полосу цитаты
                // IRichEditOle (EM_GETOLEINTERFACE) -> QueryInterface(IID_ITextDocument).
                let (mut ole, mut doc) = (0isize, 0isize);
                if send(EM_GETOLEINTERFACE, 0, ptr(&mut ole)) != 0 && ole != 0 { c2(ole, 0, IID_ITEXTDOCUMENT.as_ptr() as isize, ptr(&mut doc)); }
                DOC.store(doc, Relaxed);
                send(EM_EXLIMITTEXT, 0, 0x7FFF_FFF0); // по умолчанию лимит 32767 символов: дальше ввод молча блокируется
                SetTimer(hwnd, 3, 530, 0);
                let inst = GetModuleHandleW(null());
                BAR.store(CreateWindowExW(0, w("JotBar").as_ptr(), null(), 0x5400_0000, 0, 0, 0, 0, hwnd, 2, inst, null_mut()), Relaxed); // CHILD | VISIBLE
                let tr = CreateWindowExW(0, w("SysTreeView32").as_ptr(), null(), 0x5400_0000 | 1 | 8 | 0x1000 | 0x8000, 0, 0, 0, 0, hwnd, 3, inst, null_mut()); // HASBUTTONS | FULLROWSELECT | NOHSCROLL
                let fd = CreateWindowExW(0, w("EDIT").as_ptr(), null(), 0x4400_0000 | 0x80 | 0x80_0000, 0, 0, 0, 0, hwnd, 4, inst, null_mut()); // ES_AUTOHSCROLL | WS_BORDER
                (TREE.store(tr, Relaxed), FIND.store(fd, Relaxed));
                let td = CreateWindowExW(0, w("EDIT").as_ptr(), null(), 0x4400_0000 | 0x80, 0, 0, 0, 0, hwnd, 9, inst, null_mut()); // без рамки: слит с редактором
                SendMessageW(td, 0x30, CreateFontW(-px(hwnd, 22), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, w(UI).as_ptr()) as usize, 0); SendMessageW(td, 0xC5, 200, 0); // WM_SETFONT, EM_SETLIMITTEXT
                TITLE.store(td, Relaxed);
                let f = CreateFontW(-px(hwnd, 15), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w(UI).as_ptr());
                let tf = CreateFontW(-px(hwnd, 13), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w(UI).as_ptr()); // дерево мельче поля поиска
                SendMessageW(tr, 0x30, tf as usize, 0); SendMessageW(fd, 0x30, f as usize, 0); // WM_SETFONT
                SendMessageW(tr, 0x112C, 0x44, 0x44); // TVM_SETEXTENDEDSTYLE: DOUBLEBUFFER | FADEINOUTEXPANDOS
                SendMessageW(tr, 0x111B, px(hwnd, 22) as usize, 0); // TVM_SETITEMHEIGHT
                let gf = CreateFontW(-px(hwnd, 14), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe MDL2 Assets").as_ptr());
                for (k, (t, st, f)) in [("", 0x201u32, f), ("\u{E70E}", 0x301, gf), ("\u{E70D}", 0x301, gf), ("\u{E711}", 0x301, gf)].into_iter().enumerate() { // SS_CENTER | SS_CENTERIMAGE (| SS_NOTIFY: клик приходит как WM_COMMAND)
                    let c = CreateWindowExW(0, w("STATIC").as_ptr(), w(t).as_ptr(), 0x4400_0000 | st, 0, 0, 0, 0, hwnd, 5 + k as isize, inst, null_mut());
                    SendMessageW(c, 0x30, f as usize, 0); SRCH[k].store(c, Relaxed);
                }
                SendMessageW(fd, 0x1501, 1, w("Поиск").as_ptr() as isize); // EM_SETCUEBANNER (нужны стили v6)
                // Значки - из системного списка: те же, что в Проводнике.
                let mut fi: ShFileInfo = zeroed();
                for (i, (n, a)) in [(".md", 0x80u32), ("папка", 0x10)].iter().enumerate() {
                    let il = SHGetFileInfoW(w(n).as_ptr(), *a, &mut fi, size_of::<ShFileInfo>() as u32, 0x4000 | 0x1 | 0x10); // SYSICONINDEX | SMALLICON | USEFILEATTRIBUTES
                    ICONS[i].store(fi.idx, Relaxed);
                    if i == 0 { SendMessageW(tr, 0x1109, 0, il); } // TVM_SETIMAGELIST, TVSIL_NORMAL
                }
                bar_tips(BAR.load(Relaxed));
                link_tip(hwnd, r);
            }
            0x14 => { let mut rc = [0i32; 4]; GetClientRect(hwnd, &mut rc); rect(wp as isize, 0, 0, rc[2], rc[3], th(0)); return 1; } // WM_ERASEBKGND: щель разделителя
            0x133 | 0x138 => { SetTextColor(wp as isize, if lp == SRCH[0].load(Relaxed) && NOMATCH.load(Relaxed) { 0x5A5AF0 } else { th(1) }); SetBkColor(wp as isize, th(0)); return BRUSH.load(Relaxed); } // WM_CTLCOLOREDIT: поле поиска по теме
            0x20 if (lp & 0xFFFF) == 1 => { // WM_SETCURSOR над щелью разделителя
                let mut p = [0i32; 2]; GetCursorPos(&mut p); ScreenToClient(hwnd, &mut p);
                if DRAG.load(Relaxed) || in_gap(hwnd, p) { SetCursor(LoadCursorW(0, 32644)); return 1; } // IDC_SIZEWE
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            0x4A => { let d = &*(lp as *const [usize; 3]); open_ext(PathBuf::from(if d[1] as u32 == 0 { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(d[2] as *const u16, (d[1] as u32 as usize) / 2)) })); return 1; } // WM_COPYDATA: [dwData, cbData, lpData]
            0x1C if wp != 0 => disk_check(), // WM_ACTIVATEAPP
            0x200 if DRAGF.load(Relaxed) != 0 => drag_hover(),
            0x202 | 0x205 if DRAGF.load(Relaxed) != 0 => drag_drop(), // WM_LBUTTONUP / WM_RBUTTONUP
            0x215 if DRAGF.swap(0, Relaxed) != 0 => { tmsg(0x110B, 8, 0); } // WM_CAPTURECHANGED: захват потерян (Alt+Tab) - перетаскивание отменяется
            0x201 => if in_gap(hwnd, xy(lp)) { DRAG.store(true, Relaxed); SetCapture(hwnd); }
            0x200 if DRAG.load(Relaxed) => { SBW.store((xy(lp)[0] * 96 / px(hwnd, 96)).clamp(120, 600), Relaxed); layout(); }
            0x202 => { DRAG.store(false, Relaxed); ReleaseCapture(); }
            WM_SIZE => { if BAR.load(Relaxed) != 0 { layout(); } SetTimer(hwnd, 2, 100, 0); } // таблицы зависят от ширины: перестилизация после паузы в изменении размера
            WM_DPICHANGED => { // lParam - рекомендованный системой прямоугольник окна
                let rc = &*(lp as *const [i32; 4]);
                SetWindowPos(hwnd, 0, rc[0], rc[1], rc[2] - rc[0], rc[3] - rc[1], 0x4 | 0x10); // NOZORDER | NOACTIVATE
            }
            WM_SETFOCUS => { SetFocus(rich); }
            WM_TIMER => match wp {
                2 => { KillTimer(hwnd, 2); restyle(true); }
                4 => { KillTimer(hwnd, 4); find_changed(); } // поиск: после паузы в наборе
                5 => { // автосохранение; только при реальной правке (EM_GETMODIFY), а новый файл сразу появляется в дереве
                    KillTimer(hwnd, 5);
                    if send(EM_GETMODIFY, 0, 0) != 0 {
                        let new = CUR.lock().unwrap().is_none();
                        save_file();
                        let cur = CUR.lock().unwrap().clone(); // guard отпущен до tree_select: тот вызывает open_file, которому нужен тот же замок
                        if let (true, Some(p)) = (new, cur) { let r = tmsg(0x110A, 0, 0); tree_reload(r); tree_select(r, &p); }
                    }
                }
                6 => { KillTimer(hwnd, 6); let ps = COPIED.swap(usize::MAX, Relaxed); InvalidateRect(rich, &copy_at(ps), 0); } // конец галки на кнопке копирования
                3 => { let r = *CARET.lock().unwrap(); if r[2] > r[0] { BLINK.fetch_xor(true, Relaxed); InvalidateRect(rich, &r, 0); } } // мигание своей каретки
                _ => if GetKeyState(1) >= 0 { KillTimer(hwnd, 1); update(); },
            },
            WM_COMMAND if lp == rich && ((wp >> 16) & 0xFFFF) as u32 == EN_CHANGE => { DIRTY.store(true, Relaxed); SetTimer(hwnd, 5, 1000, 0); update(); } // автосохранение: через секунду тишины
            WM_COMMAND if lp == TITLE.load(Relaxed) && ((wp >> 16) & 0xFFFF) == 0x200 => title_commit(), // EN_KILLFOCUS
            WM_COMMAND if lp == FIND.load(Relaxed) && ((wp >> 16) & 0xFFFF) as u32 == EN_CHANGE => { SetTimer(hwnd, 4, 250, 0); }
            WM_COMMAND if lp != 0 && (wp >> 16) == 0 && SRCH.iter().any(|c| c.load(Relaxed) == lp) => match wp & 0xFFFF { 6 => find_jump(-1, false), 7 => find_jump(1, false), 8 => command(20), _ => {} }, // клики по значкам полосы поиска
            WM_COMMAND if lp == 0 => command(wp & 0xFFFF), // кнопки панели
            WM_NOTIFY if (*(lp as *const NmHdr)).code == 0xFFFF_FDEE && (*(lp as *const NmHdr)).id_from == rich as usize => tip_text(lp), // TTN_GETDISPINFOW
            WM_NOTIFY if (*(lp as *const NmHdr)).hwnd_from == TREE.load(Relaxed) => { if let Some(r) = tree_draw(lp) { return r; } tree_notify(lp) }
            WM_NOTIFY if (*(lp as *const NmHdr)).hwnd_from == rich && (*(lp as *const NmHdr)).code == EN_SELCHANGE => update(),
            WM_CLOSE => if QUIT.load(Relaxed) { DestroyWindow(hwnd); } else { go_mini(); }, // крестик - в мини-режим; выход: Ctrl+Q или меню значка
            0x11 => return flush() as isize, // WM_QUERYENDSESSION: заметка сохраняется до выключения Windows; не сохранилась - выключение откладывается
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    0
}

fn main() {
    let arg = std::env::args_os().nth(1).map(|a| std::path::absolute(&a).unwrap_or_else(|_| a.into())); // только полный путь: с относительным SHFileOperationW удаляет мимо корзины
    let (root, file) = match arg {
        Some(p) if p.is_dir() => (p, None),
        Some(p) => (p.parent().filter(|d| !d.as_os_str().is_empty()).map_or_else(|| std::env::current_dir().unwrap_or_default(), |d| d.to_path_buf()), Some(p)),
        None => (std::env::current_exe().unwrap().parent().map_or_else(|| PathBuf::from("."), |d| d.to_path_buf()), None),
    };
    ROOT.set(root).ok();
    unsafe {
        SetProcessDpiAwarenessContext(-4); // PER_MONITOR_AWARE_V2; в рантайме, чтобы не тащить манифест и build.rs
        visual_styles(); // обе до вопроса о втором экземпляре: иначе окно вопроса размыто и в старом стиле
        let o = FindWindowExW(0, 0, w("JotMainWindow").as_ptr(), null());
        if o != 0 && !ask("Jot уже запущен. Запустить второй экземпляр?") { // нет: передаём файл (если был в аргументах), показываем открытое окно и выходим
            let d: Vec<u16> = file.and_then(|f| std::path::absolute(f).ok()).map_or(vec![], |f| f.to_string_lossy().encode_utf16().collect()); // полный путь: рабочая папка у того окна другая
            let mut r = 0usize;
            SendMessageTimeoutW(o, 0x4A, 0, [0usize, d.len() * 2, d.as_ptr() as usize].as_ptr() as isize, 2, 5000, &mut r); // SMTO_ABORTIFHUNG
            SetForegroundWindow(o); // право вывести окно вперёд есть у этого процесса (на его вопрос только что ответили)
            return;
        }
        if LoadLibraryW(w("Msftedit.dll").as_ptr()) == 0 { return error_box("Не найден Msftedit.dll."); } // регистрирует RICHEDIT50W
        let (inst, class) = (GetModuleHandleW(null()), w("JotMainWindow"));
        let wc = WndClassExW { cb_size: size_of::<WndClassExW>() as u32, style: 0, proc_: wnd_proc, cls_extra: 0, wnd_extra: 0, inst, icon: 0, cursor: LoadCursorW(0, 32512), bg: 0, menu: null(), class: class.as_ptr(), icon_sm: 0 };
        let bn = w("JotBar");
        let bar = WndClassExW { cb_size: wc.cb_size, style: 3, // CS_HREDRAW | CS_VREDRAW: иначе при растягивании остаются обрывки значков со старых позиций
         proc_: bar_proc, cls_extra: 0, wnd_extra: 0, inst, icon: 0, cursor: wc.cursor, bg: 0, menu: null(), class: bn.as_ptr(), icon_sm: 0 };
        let mn = w("JotMini");
        let mini = WndClassExW { cb_size: wc.cb_size, style: 0, proc_: mini_proc, cls_extra: 0, wnd_extra: 0, inst, icon: 0, cursor: LoadCursorW(0, 32649), bg: 0, menu: null(), class: mn.as_ptr(), icon_sm: 0 }; // IDC_HAND
        let hn = w("JotHelp");
        let hl = WndClassExW { cb_size: wc.cb_size, style: 0, proc_: DefWindowProcW, cls_extra: 0, wnd_extra: 0, inst, icon: 0, cursor: wc.cursor, bg: 6, menu: null(), class: hn.as_ptr(), icon_sm: 0 }; // bg 6 = COLOR_WINDOW + 1
        if RegisterClassExW(&wc) == 0 || RegisterClassExW(&bar) == 0 || RegisterClassExW(&hl) == 0 || RegisterClassExW(&mini) == 0 { return error_box("RegisterClassExW не удалось."); }
        let hwnd = CreateWindowExW(0, class.as_ptr(), w("Jot").as_ptr(), WS_OVERLAPPEDWINDOW | 0x0200_0000, i32::MIN, i32::MIN, 1000, 720, 0, 0, inst, null_mut());
        if hwnd == 0 { return error_box("CreateWindowExW не удалось."); }
        set_icons(hwnd);
        if DOC.load(Relaxed) == 0 { error_box("ITextDocument недоступен: подсветка отключена."); }
        else { build_templates(); }
        send(EM_SETBKGNDCOLOR, 0, th(0) as isize);
        send(EM_SETEVENTMASK, 0, ENM_EVENTS);
        apply_theme();
        tree_reset();
        restyle(true);
        if let Some(f) = file { open_file(f.clone()); tree_select(tmsg(0x110A, 0, 0), &f); }
        set_title("");
        layout();
        ShowWindow(hwnd, 5);
        SetFocus(RICH.load(Relaxed));
        let mut msg: Msg = zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            let (ctrl, ed) = (GetKeyState(0x11) < 0, msg.hwnd == RICH.load(Relaxed)); // ed: сообщение для редактора (а не для дерева или поля поиска)
            // Горячие клавиши по коду клавиши VK, а не по символу: работают в русской раскладке. Общие: S, Q, T, N, F; для редактора ещё C, V, X (отдаём подклассу RichEdit как WM_COPY/WM_PASTE/WM_CUT: один путь с контекстным меню), B, I, U, K.
            if msg.message == WM_KEYDOWN && msg.wparam == 0x1B && msg.hwnd == HELPR.load(Relaxed) { DestroyWindow(HELPW.swap(0, Relaxed)); SetFocus(RICH.load(Relaxed)); continue; }
            if msg.message == WM_KEYDOWN && msg.hwnd == TITLE.load(Relaxed) && matches!(msg.wparam, 0x0D | 0x1B) { if msg.wparam == 0x1B { title_text(); } SetFocus(RICH.load(Relaxed)); continue; } // уход фокуса сам зовёт переименование
            if msg.message == WM_KEYDOWN && SEARCH.load(Relaxed) && (msg.hwnd == FIND.load(Relaxed) && matches!(msg.wparam, 0x0D | 0x1B) || msg.wparam == 0x72) { // Enter / Shift+Enter / F3 - дальше и назад, Esc - закрыть
                if msg.wparam == 0x1B { command(20); } else { find_jump(if GetKeyState(0x10) < 0 { -1 } else { 1 }, false); }
                continue;
            }
            if msg.message == WM_KEYDOWN && ctrl {
                let id = match msg.wparam { 0x53 => 101, 0x51 => 102, 0x54 => 15, 0xDC | 0xBE => 18, 0x4E => 2, 0x46 => 103, _ if ed => match msg.wparam { 0x43 => 104, 0x56 => 105, 0x58 => 106, 0x42 => 8, 0x49 => 9, 0x55 => 10, 0x4B => 14, _ => 0 }, _ => 0 };
                if id != 0 {
                    match id {
                        101 => { save_file(); }
                        102 => { quit(); }
                        103 => if SEARCH.load(Relaxed) { SetFocus(FIND.load(Relaxed)); SendMessageW(FIND.load(Relaxed), 0xB1, 0, -1); } else { command(19); }, // Ctrl+F: открыть поиск или вернуть фокус в поле
                        104 => { send(WM_COPY, 0, 0); } 105 => { send(WM_PASTE, 0, 0); } 106 => { send(WM_CUT, 0, 0); }
                        _ => command(id),
                    }
                    continue;
                }
            }
            if ed && msg.message == WM_KEYDOWN && (msg.wparam == 0x08 || msg.wparam == 0x2E) && in_table_row() && del_br(msg.wparam == 0x08) { continue; } // VK_BACK, VK_DELETE
            // Shift+Enter в строке таблицы: перенос внутри ячейки ("<br>"), строка таблицы остаётся одной строкой текста.
            if ed && msg.message == WM_KEYDOWN && msg.wparam == 0x0D && GetKeyState(0x10) < 0 && in_table_row() { insert("<br>"); continue; }
            if ed && msg.message == WM_KEYDOWN && msg.wparam == 0x0D && GetKeyState(0x10) >= 0 && !ctrl && in_table_row() && table_enter() { continue; } // Enter не рвёт таблицу
            if ed && msg.message == WM_KEYDOWN && msg.wparam == 0x0D && GetKeyState(0x10) >= 0 && !ctrl && list_enter() { continue; } // Enter продолжает список
            // Колесо над редактором: своя прокрутка строками вместо встроенной плавной с разгоном. Дельты копим до WHEEL_DELTA=120 (высокоточные колёса шлют меньше); число строк - из настроек системы.
            if ed && msg.message == WM_MOUSEWHEEL && !ctrl {
                let d = (msg.wparam >> 16) as u16 as i16 as i32; // дельта колеса копится в целевой позиции в пикселях; шаги по таймеру (rich_proc, id 77)
                let mut lines = 3u32;
                SystemParametersInfoW(0x68, 0, &mut lines as *mut u32 as *mut c_void, 0); // SPI_GETWHEELSCROLLLINES
                let lh = (base_pt() * 1.4 * GetDpiForWindow(RICH.load(Relaxed)).max(96) as f32 / 72.0) as i32;
                let mut c = [0i32; 2];
                send(EM_GETSCROLLPOS, 0, c.as_mut_ptr() as isize);
                let base = if SCRT.load(Relaxed) >= 0 { SCRT.load(Relaxed) } else { c[1] };
                SCRT.store((base - d * lines.min(10) as i32 * lh * 19 / 10 / 120).max(0), Relaxed); // 1.9: путь за одно движение колеса почти вдвое длиннее прежнего
                SetTimer(RICH.load(Relaxed), 77, 12, 0);
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

