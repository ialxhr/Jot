// ======== v0.1 попросил ИИ максимально обогатить код комментариями ========
// ==========================================================================
//  JOT - Markdown-редактор заметок для Windows. Файл main_comment.rs:
//  это тот же код, что в main.rs, но с подробными комментариями для новичка.
//  Код НЕ менялся, добавлены только строки, начинающиеся с // .
// ==========================================================================
//  КАК ЧИТАТЬ ЭТОТ ФАЙЛ
//   * Всё, что после // - комментарий: компьютер его игнорирует.
//   * Заголовки блоков выглядят так:  // ===== ИМЯ: что это =====
//   * Пометка "ЧТО МОЖНО МЕНЯТЬ" - место, где безопасно подправить цвет,
//     размер, текст и т.п. После правки соберите программу заново:
//         cargo build --release
//   * Если после правки есть ошибка - верните старое значение: компилятор
//     Rust подробно пишет, в какой строке проблема.
//  БЫСТРЫЙ УКАЗАТЕЛЬ: ГДЕ ЧТО МЕНЯТЬ
//   * Цвета тем (тёмная/светлая)  -> const THEMES (около 130-й строки)
//   * Цвета плашек ">[!note]"     -> const KINDS
//   * Шрифты текста и кода        -> const UI и const CODE
//   * Размеры заголовков          -> const HEADING_SCALE
//   * Размер шрифта по умолчанию  -> static BASE (11 пт)
//   * Кнопки панели инструментов  -> ищите BTNS (в третьей части файла)
//   * Горячие клавиши, окно, main -> четвёртая часть файла
//  МИНИ-СЛОВАРЬ RUST (что встречается чаще всего)
//   fn имя(...) { }     - функция (именованный набор действий)
//   let x = 5;          - переменная; let mut x - переменную можно менять
//   const / static      - константа / глобальная переменная на всю программу
//   struct              - "запись": набор именованных полей
//   Option<T>           - значение или "ничего": Some(значение) либо None
//   match x { .. }      - выбор по значению (как переключатель)
//   if let Some(v) = .. - "если значение есть, назови его v и выполни блок"
//   &x / &mut x         - ссылка на x (только читать / можно менять)
//   as u32, as i32      - преобразование числа в другой числовой тип
//   u8 u16 u32 u64      - целые без знака (8/16/32/64 бита); i32 isize - со знаком
//   f32                 - число с дробной частью
//   Vec<T>              - растущий список; String - строка; &str - кусок строки
//   |a| a + 1           - маленькая безымянная функция ("замыкание")
//   unsafe { }          - блок, где программист сам отвечает за безопасность
//                         (нужен для вызовов Windows API и указателей)
//   x?                  - "если ошибка/ничего - выйти из функции сразу"
//   0xFF                - число в шестнадцатеричной записи (0x10 = 16)
//   format!("{}", x)    - собрать строку из частей; matches! - проверка вида
//   Relaxed             - простейший режим чтения/записи атомарных переменных
//  WinAPI: программа общается с Windows так: создаёт окна и шлёт им
//  "сообщения" (число-команда + два параметра wParam/lParam). Имена вида
//  WM_... - сообщения окну, EM_... - сообщения полю редактирования.
// Jot (Rust), прототип: RichEdit + скрытие разметки, Per-Monitor DPI v2, атомарное сохранение, светлая/тёмная тема.
// (Ниже - исходный комментарий автора: как собирать и запускать.)
// Сборка: cargo build --release. Запуск: cargo run -- файл.md. Ctrl+S сохранить, Ctrl+Q выйти, Ctrl+T тема.
// Стили кладутся через TOM (ITextRange::SetFont с заготовками-дубликатами ITextFont), а НЕ через EM_SETCHARFORMAT: тот красит только
// выделение, и каждое программное выделение двигало прокрутку и рвало мышиное выделение. TOM диапазон выделения и прокрутки не трогает.
// Ноль крейтов: WinAPI/COM объявлены руками. Константы и порядок методов vtable сверены с richedit.h/winuser.h/tom.h (mingw-w64),
// windows-docs-rs и документацией Microsoft; WS_OVERLAPPEDWINDOW=0x00CF0000 и MB_ICONERROR=MB_ICONHAND=0x10 - по сумме/псевдониму значений.
// Атрибут крейта: на Windows собрать как "оконное" приложение, то есть
// БЕЗ чёрного окна консоли. Уберёте строку - при запуске появится консоль.
#![cfg_attr(windows, windows_subsystem = "windows")]
// use - "подключить имена": здесь берём из стандартной библиотеки Rust
// атомарные числа (AtomicBool, AtomicI32 и т.д.). Это глобальные переменные,
// которые безопасно читать и менять из любого места программы.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicI32, AtomicI64, AtomicIsize, AtomicUsize, Ordering::Relaxed};
use std::{collections::{HashMap, HashSet}, path::Path, ffi::c_void, mem::size_of, mem::transmute, mem::zeroed, path::PathBuf, ptr::null, ptr::null_mut, sync::LazyLock, sync::Mutex, sync::OnceLock};

// ===== СТРУКТУРЫ WinAPI: описание данных, которые ждёт Windows =====
// #[repr(C)] значит "расположить поля в памяти так же, как в языке C", иначе
// Windows не поймёт структуру. Msg - одно сообщение из очереди окна
// (какое окно, номер сообщения, два параметра, время, позиция мыши).
#[repr(C)] struct Msg { hwnd: isize, message: u32, wparam: usize, lparam: isize, time: u32, pt: [i32; 2], l_private: u32 }
// Тип "оконная процедура": функция, которую Windows вызывает для каждого
// сообщения окна (нажатие клавиши, перерисовка и т.д.). Главная такая
// функция программы - в четвёртой части файла.
type WndProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;
// WndClassExW - "класс окна": шаблон (иконка, курсор, фон, процедура),
// по которому потом создаются окна. Регистрируется функцией RegisterClassExW.
#[repr(C)] struct WndClassExW { cb_size: u32, style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, inst: isize, icon: isize, cursor: isize, bg: isize, menu: *const u16, class: *const u16, icon_sm: isize }
// NmHdr - заголовок уведомления (WM_NOTIFY), которое элементы управления
// (дерево, подсказки) присылают окну-родителю: кто прислал и какой код.
#[repr(C)] struct NmHdr { hwnd_from: isize, id_from: usize, code: u32 }
// GETTEXTEX; GETTEXTLENGTHEX и SETTEXTEX имеют ту же раскладку первых двух полей (flags, codepage).
// TextEx - параметры для получения/установки текста в RichEdit
// (кодировка, флаги). Поле codepage = 1200 значит UTF-16.
#[repr(C)] struct TextEx { cb: u32, flags: u32, codepage: u32, def_char: *const u8, used_def: *mut i32 }

// ===== ОБЪЯВЛЕНИЯ ФУНКЦИЙ WINDOWS (WinAPI) =====
// Windows хранит функции в библиотеках (user32.dll, gdi32.dll и др.). Здесь
// мы сообщаем Rust: "такая функция есть, вот её аргументы". Библиотек-обёрток
// (крейтов) в проекте нет - всё объявлено вручную. Группа user32 - окна,
// сообщения, мышь, клавиатура, буфер обмена, меню, таймеры.
// Ничего менять не нужно; добавляйте сюда строку, только если вызываете
// новую функцию Windows.
#[link(name = "user32")]
// extern "system" - функции вызываются по правилам Windows (stdcall/x64).
// unsafe - Rust не может проверить такие вызовы, поэтому они помечены как
// "на ответственности автора".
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
// Группа shell32: оболочка Windows - открыть файл/ссылку (ShellExecuteW),
// иконки файлов, перенос в корзину (SHFileOperationW), приём файлов
// перетаскиванием (Drag*), диалог выбора папки (SHBrowseForFolderW).
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    fn SHGetFileInfoW(path: *const u16, attr: u32, sfi: *mut ShFileInfo, cb: u32, flags: u32) -> isize;
    fn SHFileOperationW(op: *mut ShFileOp) -> i32;
    fn DragAcceptFiles(h: isize, on: i32); fn DragQueryFileW(hd: isize, i: u32, buf: *mut u16, cch: u32) -> u32; fn DragQueryPoint(hd: isize, p: *mut [i32; 2]) -> i32; fn DragFinish(hd: isize);
    fn SHBrowseForFolderW(bi: *const [usize; 8]) -> isize; fn SHGetPathFromIDListW(pidl: isize, path: *mut u16) -> i32;
}
// comctl32: стандартные элементы управления (дерево, подсказки);
// InitCommonControlsEx включает их при старте.
#[link(name = "comctl32")]
unsafe extern "system" { fn InitCommonControlsEx(icc: *const [u32; 2]) -> i32; }
// uxtheme: темы оформления. SetWindowTheme позволяет показать дерево
// в тёмной теме ("DarkMode_Explorer").
#[link(name = "uxtheme")]
unsafe extern "system" { fn SetWindowTheme(h: isize, app: *const u16, ids: *const u16) -> i32; }
// Структуры для оболочки и дерева (размеры в байтах посчитаны для 64 бит;
// автор сверял их по заголовкам C). Если Windows читает структуру не с тех
// смещений - будут странные сбои, поэтому поля не переставляйте.
// Раскладки x64 (mingw-w64 commctrl.h/shellapi.h, смещения посчитаны по порядку полей): SHFILEINFOW 696 байт, SHFILEOPSTRUCTW 56 байт (на x64 без упаковки).
#[repr(C)] struct ShFileInfo { icon: isize, idx: i32, attr: u32, name: [u16; 260], kind: [u16; 80] }
#[repr(C)] struct ShFileOp { hwnd: isize, func: u32, from: *const u16, to: *const u16, flags: u16, aborted: i32, map: isize, title: *const u16 }
// TVINSERTSTRUCTW с TVITEMEXW (80 байт) после hParent/hInsertAfter; поля TVITEMW по порядку.
#[repr(C)] struct TvIns { parent: isize, after: isize, mask: u32, h_item: isize, state: u32, smask: u32, text: *const u16, cch: i32, img: i32, simg: i32, kids: i32, param: isize, pad: [u8; 24] }
// NMTREEVIEWW: заголовок, action, два TVITEMW по 56 байт ([isize; 7]: [1] = hItem, [6] = lParam), точка.
#[repr(C)] struct NmTv { hdr: NmHdr, action: u32, _p: u32, old: [isize; 7], new: [isize; 7], pt: [i32; 2] }
#[repr(C)] struct TipInfo { cb: u32, flags: u32, hwnd: isize, id: usize, rc: [i32; 4], inst: isize, text: *const u16, param: isize, res: isize }
// msimg32: AlphaBlend - рисование с полупрозрачностью (для картинок и
// подсветки поверх текста).
#[link(name = "msimg32")]
unsafe extern "system" { fn AlphaBlend(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, sw: i32, sh: i32, bf: u32) -> i32; }
// gdi32 - графика Windows ("GDI"): кисти (CreateSolidBrush), перья,
// шрифты (CreateFontW), вывод текста (TextOutW), рисование в памяти
// (CreateCompatibleDC/BitBlt) и области обрезки. Всё, что программа рисует
// сама поверх текста (рамки таблиц, чекбоксы, картинки), идёт через это.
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
// kernel32: ядро Windows - память (Global*), время (GetLocalTime), загрузка
// библиотек (LoadLibraryW), K32EmptyWorkingSet сбрасывает лишнюю память
// процесса, CreateActCtxW включает манифест (современные стили/DPI).
#[link(name = "kernel32")]
unsafe extern "system" { fn K32EmptyWorkingSet(p: isize) -> i32; fn GetCurrentProcess() -> isize; fn GetModuleHandleW(name: *const u16) -> isize; fn LoadLibraryW(name: *const u16) -> isize; fn GetLocalTime(t: *mut [u16; 8]);
    fn CreateActCtxW(c: *const [usize; 7]) -> isize; fn ActivateActCtx(h: isize, cookie: *mut usize) -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize; fn GlobalLock(h: isize) -> *mut c_void; fn GlobalUnlock(h: isize) -> i32; fn GlobalSize(h: isize) -> usize; }
// ole32: COM (технология Microsoft). Через неё программа получает от
// RichEdit интерфейс TOM для стилизации текста.
#[link(name = "ole32")]
unsafe extern "system" { fn CoInitializeEx(r: isize, f: u32) -> i32; fn RevokeDragDrop(h: isize) -> i32; fn CoCreateInstance(clsid: *const u8, outer: isize, ctx: u32, iid: *const u8, out: *mut isize) -> i32; }
// oleaut32: строки BSTR для COM (SysAllocString/SysFreeString).
#[link(name = "oleaut32")]
unsafe extern "system" { fn SysAllocString(s: *const u16) -> *mut u16; fn SysFreeString(s: *mut u16); }
// ===== SelectObj: безопасный выбор кисти/шрифта в контекст рисования =====
// Идея "охранника": пока объект SelectObj жив, выбранный объект активен;
// когда он выходит из области видимости, срабатывает Drop и старый объект
// возвращается автоматически. Так не бывает утечек ресурсов Windows.
// Выбор GDI-объекта в DC с автоматическим возвратом прежнего при выходе из области: шрифт, выбранный в DC, удалить нельзя (утечка на каждую перерисовку).
struct SelectObj { dc: isize, old: isize }
impl SelectObj { fn new(dc: isize, obj: isize) -> Self { Self { dc, old: unsafe { SelectObject(dc, obj) } } } }
impl Drop for SelectObj { fn drop(&mut self) { if self.dc != 0 && self.old != 0 { unsafe { SelectObject(self.dc, self.old); } } } }

// ===== КОНСТАНТЫ СООБЩЕНИЙ WINDOWS =====
// Номера сообщений. WM_CREATE - окно создано, WM_DESTROY - уничтожается,
// WM_SIZE - изменили размер, WM_SETFOCUS - получило фокус, WM_CLOSE - просят
// закрыть, WM_NOTIFY - уведомление от дочернего элемента, WM_KEYDOWN -
// нажата клавиша, WM_COMMAND - выбрана команда (кнопка/меню), WM_TIMER -
// сработал таймер, WM_MOUSEWHEEL - колесо мыши, WM_DPICHANGED - сменился
// масштаб экрана. Менять номера нельзя - их задаёт Windows.
const WM_CREATE: u32 = 1; const WM_DESTROY: u32 = 2; const WM_SIZE: u32 = 5; const WM_SETFOCUS: u32 = 7;
const WM_CLOSE: u32 = 0x10; const WM_NOTIFY: u32 = 0x4E; const WM_KEYDOWN: u32 = 0x100; const WM_COMMAND: u32 = 0x111;
const WM_TIMER: u32 = 0x113; const WM_MOUSEWHEEL: u32 = 0x20A; const WM_DPICHANGED: u32 = 0x2E0;
// ЧТО МОЖНО МЕНЯТЬ: TV_PAD - отступ текста сверху и снизу внутри строки
// таблицы (в пунктах). Больше число - строки таблицы выше.
const TV_PAD: f32 = 3.5; // TV_PAD - поля текста в строке таблицы сверху/снизу, пт
// Ещё сообщения: WM_CUT/WM_COPY/WM_PASTE - вырезать/копировать/вставить,
// WM_PAINT - окну нужно перерисоваться, WM_LBUTTONDOWN - нажата левая кнопка
// мыши. EM_... - команды полю RichEdit: заменить выделение, узнать символ
// под точкой мыши, номер строки, границы текста и т.п.
const WM_CUT: u32 = 0x300; const WM_COPY: u32 = 0x301; const WM_PASTE: u32 = 0x302; const EM_REPLACESEL: u32 = 0xC2; const WM_PAINT: u32 = 0xF; const WM_LBUTTONDOWN: u32 = 0x201; const EM_CHARFROMPOS: u32 = 0xD7; const EM_LINEINDEX: u32 = 0xBB; const EM_SETMARGINS: u32 = 0xD3; const EM_GETFIRSTVISIBLELINE: u32 = 0xCE; const EM_POSFROMCHAR: u32 = 0xD6;
const EM_GETMODIFY: u32 = 0xB8; const EM_SETMODIFY: u32 = 0xB9; const EM_LINEFROMCHAR: u32 = 0xC9;
const EM_EXLIMITTEXT: u32 = 0x400 + 53; const EM_GETSCROLLPOS: u32 = 0x400 + 221; const EM_SETSCROLLPOS: u32 = 0x400 + 222; const EM_EXGETSEL: u32 = 0x400 + 52; const EM_EXSETSEL: u32 = 0x400 + 55; const EM_GETOLEINTERFACE: u32 = 0x400 + 60; const EM_SETBKGNDCOLOR: u32 = 0x400 + 67; const EM_SETEVENTMASK: u32 = 0x400 + 69;
const EM_GETTEXTEX: u32 = 0x400 + 94; const EM_GETTEXTLENGTHEX: u32 = 0x400 + 95; const EM_SETTEXTEX: u32 = 0x400 + 97;
// EN_CHANGE - текст изменился, EN_SELCHANGE - изменилось выделение
// (RichEdit сообщает об этом окну-родителю). ENM_EVENTS - маска "какие
// события присылать".
const EN_CHANGE: u32 = 0x300; const EN_SELCHANGE: u32 = 0x702; const ENM_EVENTS: isize = 1 | 0x80000; // ENM_CHANGE | ENM_SELCHANGE
// Флаги чтения текста из RichEdit: GT_RAWTEXT - без служебных вставок,
// GTL_NUMCHARS - считать символы; CP_UTF16 - кодировка UTF-16.
const GT_RAWTEXT: u32 = 4; const GTL_NUMCHARS: u32 = 8; const CP_UTF16: u32 = 1200;
// Константы TOM (интерфейс стилизации): TRUE=-1 "включить", U - "не менять
// это свойство", TOM_SUSPEND/TOM_RESUME - приостановить/возобновить запись
// в историю отмены (Ctrl+Z).
// tom.h: tomTrue=-1, tomFalse=0, tomUndefined=-9999999 (для дубликата шрифта: "не менять"), tomSuspend/tomResume - пауза отмены с сохранением буфера.
const TRUE: isize = -1; const U: isize = -9999999; const TOM_SUSPEND: isize = -9999995; const TOM_RESUME: isize = -9999994;
// Идентификатор (GUID) интерфейса ITextDocument: по нему у RichEdit просят
// "дай мне объект для работы с форматированием". Это 16 байт, менять нельзя.
// IID_ITextDocument {8CC497C0-A1DF-11CE-8098-00AA0047BE5D} в порядке байт GUID (little-endian для первых трёх полей).
const IID_ITEXTDOCUMENT: [u8; 16] = [0xC0, 0x97, 0xC4, 0x8C, 0xDF, 0xA1, 0xCE, 0x11, 0x80, 0x98, 0x00, 0xAA, 0x00, 0x47, 0xBE, 0x5D];
// Стиль окна поля редактирования: дочернее, видимое, с вертикальной
// прокруткой, многострочное и т.д. (расшифровка флагов в конце строки).
const WS_CHILD_RICH: u32 = 0x4000_0000 | 0x1000_0000 | 0x20_0000 | 4 | 0x40 | 0x100 | 0x1000; // CHILD|VISIBLE|VSCROLL|MULTILINE|AUTOVSCROLL|NOHIDESEL|WANTRETURN
// Стиль обычного главного окна (заголовок, рамка, кнопки свернуть/развернуть).
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
// ЧТО МОЖНО МЕНЯТЬ: размер заголовков # .. ###### относительно обычного
// текста. 1.8 = заголовок первого уровня в 1.8 раза крупнее. Шесть чисел -
// по одному на каждый уровень. Хотите крупнее - увеличьте числа.
const HEADING_SCALE: [f32; 6] = [1.8, 1.5, 1.3, 1.15, 1.05, 1.0];
// ЧТО МОЖНО МЕНЯТЬ: имя шрифта обычного текста. Должен быть установлен в
// Windows (например "Segoe UI", "Arial", "Calibri").
const UI: &str = "Segoe UI";
// ЧТО МОЖНО МЕНЯТЬ: имя моноширинного шрифта для кода ("Consolas",
// "Courier New", "Cascadia Mono").
const CODE: &str = "Consolas";
// ===== THEMES: цвета тем =====
// ЧТО МОЖНО МЕНЯТЬ: две строки по шесть цветов - первая СВЕТЛАЯ тема,
// вторая ТЁМНАЯ. Порядок цветов: фон окна, текст, фон блока кода, текст
// кода, приглушённый серый (подписи), цвет ссылок.
// ВАЖНО: цвет записан как 0xBBGGRR - то есть СИНИЙ-ЗЕЛЁНЫЙ-КРАСНЫЙ, а не
// привычный RRGGBB! Пример: красный 0x0000FF, зелёный 0x00FF00,
// синий 0xFF0000, белый 0xFFFFFF, чёрный 0x000000.
// Например, чтобы сделать ссылки в светлой теме красными, замените
// последнее число первой строки (0xC06000) на 0x0000C0.
// Цвета COLORREF (0x00BBGGRR): [фон окна, текст, фон кода, текст кода, приглушённый (язык у блока кода), ссылка]. Контраст текста на своём фоне не ниже ~5:1.
const THEMES: [[u32; 6]; 2] = [[0xFFFFFF, 0x202020, 0xF1EEEC, 0x2C39B3, 0x6A6057, 0xC06000], [0x1E1E1E, 0xD4D4D4, 0x393633, 0x6FA1E3, 0xAEA59D, 0xFEA86E]];
// ===== KINDS: цвета плашек-callout ("> [!note] Заголовок") =====
// ЧТО МОЖНО МЕНЯТЬ: каждая пара - слова-названия видов (через пробел) и
// цвет (тот же порядок BBGGRR). Например, виды "note info" красятся
// в 0xDC823C. Можно добавить свои слова в строку или сменить цвет.
// Если вид не найден, берётся приглушённый серый цвет темы.
// Callout "> [!тип] заголовок": виды (слова типа через пробел, цвет COLORREF); не найденный тип - приглушённый (индекс 4). Цвета средней яркости: читаются на обеих темах.
const KINDS: [(&str, u32); 4] = [("note info", 0xDC823C), ("tip success check done", 0x5AA032), ("warning caution attention", 0x1E96E6), ("danger error failure bug", 0x3C3CD2)];
// ===== T_*: номера заготовок стилей =====
// Редактор хранит заготовки оформления (жирный, курсив, код, заголовок...)
// в массиве и применяет их по номеру. Эти константы - имена номеров.
// Добавляя новый стиль, нужно завести здесь новый номер и заполнить
// заготовку в функции создания заготовок (поищите "T_MARK").
// Индексы заготовок стилей: база (полный сброс), заголовки h1..h6, жирный, курсив, код, подпись языка, скрыть, жирный курсив.
const T_BASE: usize = 0; const T_H: usize = 1; const T_BOLD: usize = 7; const T_ITALIC: usize = 8; const T_CODE: usize = 9; const T_INFO: usize = 10; const T_HIDE: usize = 11; const T_BI: usize = 12; const T_QUOTE: usize = 13; const T_DONE: usize = 14; const T_LINK: usize = 15; const T_STRIKE: usize = 16; const T_UNDER: usize = 17; const T_TINY: usize = 18; const T_ROW: usize = 19; const T_SEP: usize = 20; const T_CO: usize = 21; // T_CO..T_CO+4: жирный цветом вида callout
const T_MATH: usize = 26; const T_SUB: usize = 27; const T_SUP: usize = 28; const T_MARK: usize = 29; const T_CB: usize = 30; const T_CBMARK: usize = 31; // T_MATH: формула \(..\) (шрифт), T_SUB/T_SUP: индексы, T_MARK: ==выделение==, T_CB: блок кода, T_CBMARK: "[ ]"/"[x]" цветом фона - текст не мелькает до отрисовки квадрата
// WM_CONTEXTMENU - правый клик (контекстное меню), EM_CANUNDO/WM_UNDO -
// можно ли отменить / отменить.
const WM_CONTEXTMENU: u32 = 0x7B; const EM_CANUNDO: u32 = 0xC6; const WM_UNDO: u32 = 0x304;

// ===== ГЛОБАЛЬНОЕ СОСТОЯНИЕ ПРОГРАММЫ (static) =====
// Окно Windows вызывает нашу процедуру без дополнительных данных, поэтому
// всё общее хранится в глобальных переменных. Atomic* - числа/флаги,
// безопасные для чтения и записи из разных мест. .load(Relaxed) - прочитать,
// .store(значение, Relaxed) - записать. Mutex - "замок" для сложных данных:
// .lock().unwrap() даёт доступ, пока замок у вас в руках.
// Состояние в атомиках: оконной процедуре контекст передать нечем, порт на WinAPI прямой.
// RICH - дескриптор (номер-ссылка) поля редактирования, где пишется текст.
// MAIN - дескриптор главного окна. Дескриптор (HWND) - то, как Windows
// называет окно; 0 значит "окна нет".
static RICH: AtomicIsize = AtomicIsize::new(0);
static MAIN: AtomicIsize = AtomicIsize::new(0);
// DOC и RNG - COM-объекты TOM для стилизации (см. раздел про COM ниже).
// TPL - 32 заготовки шрифтов (по номерам T_*).
static DOC: AtomicIsize = AtomicIsize::new(0); // ITextDocument*, живёт столько же, сколько окно
static RNG: AtomicIsize = AtomicIsize::new(0); // ITextRange* на время одной перестилизации
static TPL: [AtomicIsize; 32] = [const { AtomicIsize::new(0) }; 32]; // ITextFont-дубликаты
// IN_RESTYLE - идёт ли сейчас перестилизация (чтобы её же события не
// запускали её снова). DIRTY - "текст изменился, нужно перестилизовать".
static IN_RESTYLE: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(true);
// SCR, BLINK, CARET - служебные значения для рисования собственной каретки
// (мигающей черты) внутри ячейки таблицы: прокрутка, фаза мигания, прямоугольник.
static SCR: AtomicI32 = AtomicI32::new(0); // прокрутка (px) при последней отрисовке оверлея: разница сдвигает прямоугольник своей каретки
static BLINK: AtomicBool = AtomicBool::new(true); // фаза мигания своей каретки в ячейке таблицы
static CARET: Mutex<[i32; 4]> = Mutex::new([0; 4]); // её прямоугольник (нули - не рисуется), обновляет decorate
// DARK - сейчас тёмная тема (true) или светлая (false). Переключается Ctrl+T.
// ЧТО МОЖНО МЕНЯТЬ: true/false в AtomicBool::new(...) - с какой темы
// стартует программа (true - тёмная).
static DARK: AtomicBool = AtomicBool::new(true);
// LAST_LINES и PREV - "память" последней стилизации: что было на экране,
// чтобы после правки пересчитывать только изменённый кусок, а не весь файл.
// (Это важно для скорости на больших заметках.)
// Строки выделения при последней стилизации: пока они те же и текст не менялся, проход не нужен.
static LAST_LINES: AtomicI64 = AtomicI64::new(-1);
// Снимок после последней стилизации: текст, выделение, "сирота" ```. По нему находим изменённый фрагмент (общий префикс/суффикс).
static PREV: Mutex<(Vec<u16>, usize, usize, Fx)> = Mutex::new((Vec::new(), 0, 0, Vec::new()));
// FENCES - где в тексте находятся блоки кода ```...```: внутри них
// разметка не оформляется.
// Диапазоны блоков кода [начало, конец]: внутри них разметка (> и - [ ]) не оформляется и не рисуется. Обновляется в restyle.
static FENCES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
// OLD_RICH - исходная оконная процедура RichEdit: мы "подклассируем"
// (перехватываем) поле, чтобы дорисовывать своё, а остальное отдавать ей.
static OLD_RICH: AtomicIsize = AtomicIsize::new(0); // исходная оконная процедура RichEdit (подкласс для рисования полосы цитаты и чекбоксов)
// CUR - путь к открытой заметке (None - ничего не открыто).
// ROOT - корневая папка дерева заметок (задаётся один раз при запуске).
static CUR: Mutex<Option<PathBuf>> = Mutex::new(None); // открытая заметка (None - ничего не открыто)
static ROOT: OnceLock<PathBuf> = OnceLock::new(); // корень дерева заметок
// READ - режим "показать разметку" (кнопка на панели): видны символы
// **, #, [ ] и т.п. на всех строках. PIN - окно поверх всех остальных.
static READ: AtomicBool = AtomicBool::new(false); // показать технические символы: разметка видна на всех строках
static PIN: AtomicBool = AtomicBool::new(false); // окно поверх остальных
// ===== BASE: размер основного шрифта =====
// ЧТО МОЖНО МЕНЯТЬ: стартовый размер текста в пунктах хранится хитро -
// как набор бит числа f32. 0x4130_0000 = 11.0 пт. Другие значения:
// 0x4100_0000 = 8.0, 0x4140_0000 = 12.0, 0x4160_0000 = 14.0, 0x4180_0000 = 16.0.
// Кнопки A+ / A- меняют размер во время работы (от 8 до 28 пт).
static BASE: AtomicU32 = AtomicU32::new(0x4130_0000); // размер шрифта в пт как f32 (11.0): A+ / A-
// BUILD - номер сборки: показывается в заголовке окна, чтобы видеть,
// какую именно версию вы запустили. Меняйте при каждой новой сборке.
const BUILD: &str = "25.11.2026-10";
// base_pt() - вернуть текущий размер шрифта как обычное дробное число.
fn base_pt() -> f32 { f32::from_bits(BASE.load(Relaxed)) }

// ===== МАЛЕНЬКИЕ ПОМОЩНИКИ =====
// w("текст") - превращает строку Rust в UTF-16 с нулём в конце: именно такие
// строки (u16) требуют функции Windows с буквой W в конце имени.
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
// th(i) - взять i-й цвет текущей темы из THEMES (0 фон, 1 текст, 2 фон кода,
// 3 текст кода, 4 приглушённый, 5 ссылка).
fn th(i: usize) -> u32 { THEMES[DARK.load(Relaxed) as usize][i] }
// co_color(k) - цвет плашки по номеру вида из KINDS.
fn co_color(k: usize) -> u32 { KINDS.get(k).map_or(th(4), |c| c.1) }
// error_box(текст) - показать окно с ошибкой (красный значок), заголовок "Jot".
fn error_box(t: &str) { unsafe { MessageBoxW(0, w(t).as_ptr(), w("Jot").as_ptr(), 0x10); } }
// send(сообщение, wParam, lParam) - отправить сообщение полю редактирования.
// Основной способ управлять RichEdit: "вставь текст", "дай выделение" и т.д.
fn send(msg: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(RICH.load(Relaxed), msg, wp, lp) } }
// xy(lParam) - достать координаты мыши (x, y) из параметра сообщения:
// младшие 16 бит - x, старшие - y.
fn xy(lp: isize) -> [i32; 2] { [(lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32] } // клиентские координаты мыши из lParam (со знаком)
// ===== set_title: заголовок окна =====
// Собирает "Jot · сборка <номер> · <имя заметки> [пометка]" и ставит его в
// заголовок. ЧТО МОЖНО МЕНЯТЬ: текст "Jot · сборка" в строке ниже.
fn set_title(extra: &str) {
    let n = CUR.lock().unwrap().as_ref().and_then(|p| p.file_stem().map(|s| format!(" · {}", s.to_string_lossy()))).unwrap_or_default();
    unsafe { SetWindowTextW(MAIN.load(Relaxed), w(&format!("Jot · сборка {BUILD}{n}{}", if extra.is_empty() { String::new() } else { format!(" [{extra}]") })).as_ptr()); }
}

// ===== РАЗДЕЛ COM: вызов методов интерфейсов RichEdit без библиотек =====
// RichEdit отдаёт объекты, у которых методы лежат в таблице функций
// (vtable). Мы вызываем метод по его НОМЕРУ в таблице. Типы C0..C3F - формы
// таких функций (с 0..3 целыми аргументами, либо с дробными f32).
// Читать это новичку не обязательно: достаточно знать, что c0/c1/c2/c3/cf...
// - "вызвать метод №n у COM-объекта o". Номера методов подписаны ниже.
// COM без крейтов: метод №n из vtable. Целочисленные аргументы везде isize: на x64 они идут в тех же регистрах, что и long/указатели,
// а long читается младшими 32 битами (знак сохраняется). Только float (xmm1) отдельным типом.
type C0 = unsafe extern "system" fn(isize) -> u32;
type C1 = unsafe extern "system" fn(isize, isize) -> i32;
type C2 = unsafe extern "system" fn(isize, isize, isize) -> i32;
type C3 = unsafe extern "system" fn(isize, isize, isize, isize) -> i32;
type CF = unsafe extern "system" fn(isize, f32) -> i32;
type C3F = unsafe extern "system" fn(isize, f32, f32, f32) -> i32;
type CIF = unsafe extern "system" fn(isize, isize, f32) -> i32;
// vslot - найти адрес метода №n у объекта (двойной указатель: объект ->
// таблица -> n-й элемент).
unsafe fn vslot(o: isize, n: usize) -> usize { unsafe { *(*(o as *const *const usize)).add(n) } }
// c0..cif - вызвать метод №n с нужным числом аргументов. transmute -
// "считать этот адрес как функцию такого-то вида" (небезопасно, поэтому
// внутри unsafe).
fn c0(o: isize, n: usize) { if o != 0 { unsafe { transmute::<usize, C0>(vslot(o, n))(o); } } }
fn c1(o: isize, n: usize, a: isize) -> i32 { unsafe { transmute::<usize, C1>(vslot(o, n))(o, a) } }
fn c2(o: isize, n: usize, a: isize, b: isize) -> i32 { unsafe { transmute::<usize, C2>(vslot(o, n))(o, a, b) } }
fn c3(o: isize, n: usize, a: isize, b: isize, c: isize) -> i32 { unsafe { transmute::<usize, C3>(vslot(o, n))(o, a, b, c) } }
fn cf(o: isize, n: usize, a: f32) -> i32 { unsafe { transmute::<usize, CF>(vslot(o, n))(o, a) } }
fn c3f(o: isize, n: usize, a: f32, b: f32, c: f32) -> i32 { unsafe { transmute::<usize, C3F>(vslot(o, n))(o, a, b, c) } }
fn cif(o: isize, n: usize, a: isize, b: f32) -> i32 { unsafe { transmute::<usize, CIF>(vslot(o, n))(o, a, b) } }
// ptr(&mut x) - адрес переменной как число (чтобы передать COM-методу
// место, куда записать результат).
fn ptr<T>(x: &mut T) -> isize { x as *mut T as isize }

// Справочник номеров методов (по документации Microsoft):
//  ITextDocument: 18 Freeze, 19 Unfreeze (заморозить/разморозить
//  перерисовку), 22 Undo, 24 Range (взять диапазон текста).
//  ITextRange: 19 SetFont (применить шрифт к диапазону), 28 SetRange.
//  ITextFont: 21 SetBold, 25 SetForeColor (цвет текста), 27 SetHidden
//  (скрыть), 31 SetItalic, 37 SetName, 47 SetSize и т.д.
// ITextDocument: 0 QueryInterface, 2 Release, 18 Freeze, 19 Unfreeze, 22 Undo, 24 Range. ITextRange: 18 GetFont, 19 SetFont, 28 SetRange.
// ITextFont: 7 GetDuplicate, 11 Reset, 19 SetBackColor, 21 SetBold, 25 SetForeColor, 27 SetHidden, 31 SetItalic, 37 SetName, 47 SetSize.
// new_range() - создать пустой "диапазон" текста, к которому потом
// применяют оформление (жирный, цвет...).
fn new_range() -> isize { let mut r: isize = 0; c3(DOC.load(Relaxed), 24, 0, 0, ptr(&mut r)); r }
// undo_ctl - включить/выключить запись изменений в историю Ctrl+Z.
// Нужно, чтобы стилизация (она тоже "меняет" текст) не попадала в историю
// и не мешала отмене ваших правок.
// Приостановить/возобновить запись в историю Ctrl+Z: иначе стилизация засоряет историю и сбивает курсор при отмене.
fn undo_ctl(v: isize) { c2(DOC.load(Relaxed), 22, v, 0); }

// ===== Spec: описание одной заготовки стиля =====
// Кортеж из семи значений: жирный, курсив, скрыт, размер шрифта в пт
// (0 - не менять), имя шрифта, цвет текста, цвет фона. Значение U (или 0
// для размера) означает "это свойство не трогать". Ниже по файлу из таких
// описаний строятся заготовки T_*.
// Заготовки стилей: дубликат шрифта, у которого после Reset(tomUndefined) определено только заданное. SetFont такой заготовки меняет
// только заданные свойства. Одна заготовка - много диапазонов: без выделения/освобождения шрифта на каждый вызов и с одним обновлением экрана.
// Spec: см. пояснение выше - описание одной заготовки стиля из 7 значений.
type Spec = (isize, isize, isize, f32, &'static str, isize, isize); // жирный, курсив, скрыт, размер пт (0 - не менять), имя, цвет текста, цвет фона
// lcol(): цвет подписи языка над блоком кода (```rust).
// ЧТО МОЖНО МЕНЯТЬ: первое число - для тёмной темы, второе - для светлой
// (формат 0xBBGGRR, см. THEMES).
fn lcol() -> isize { if DARK.load(Relaxed) { 0x7BC0E5 } else { 0x00679A } } // COLORREF: подпись языка у блока кода - жёлтая ночью, янтарная днём (читается на обеих заливках)
// hcol(): цвет заголовков # ... ######. ЧТО МОЖНО МЕНЯТЬ: первое число -
// тёмная тема, второе - светлая (формат 0xBBGGRR).
fn hcol() -> isize { if DARK.load(Relaxed) { 0xF0BE8C } else { 0xAA6428 } } // COLORREF: ночью пастельный голубой, днём потемнее
// ===== build_templates: создание заготовок оформления =====
// ЧТО делает: готовит 32 "образца" шрифта (жирный, курсив, код, заголовок,
// ссылка, зачёркнутый...). Потом редактор просто применяет нужный образец
// к нужному куску текста по номеру T_*. Вызывается при старте и при смене
// темы/размера шрифта (цвета и размеры зависят от них).
// ЧТО МОЖНО МЕНЯТЬ: порядок значений в каждом кортеже - см. Spec; список
// идёт в порядке номеров T_BASE, T_H.., T_BOLD, T_ITALIC, T_CODE ...
fn build_templates() {
    // Создаём диапазон r и берём из него шрифт f - с него будем делать копии.
    let (r, mut f): (isize, isize) = (new_range(), 0); // out-параметры COM пишут 8 байт: тип обязан быть isize
    c1(r, 18, ptr(&mut f)); // GetFont
    // c(i) - короткая запись "цвет темы №i как число" (замыкание).
    let c = |i| th(i) as isize;
    // Список заготовок. Первая - база: обычный текст (шрифт UI, размер
    // base_pt(), цвет текста c(1) и фон окна c(0)).
    let mut specs: Vec<Spec> = vec![(0, 0, 0, base_pt(), UI, c(1), c(0))];
    // Шесть заголовков: жирные, размер = базовый * множитель из HEADING_SCALE,
    // цвет hcol().
    specs.extend(HEADING_SCALE.iter().map(|s| (TRUE, U, U, base_pt() * s, "", hcol(), U))); // заголовки нежно-голубым
    // Дальше по порядку: жирный, курсив, код (шрифт CODE, цвета кода), подпись
    // языка (жирная, 9 пт - ЧТО МОЖНО МЕНЯТЬ: число 9.0), скрытый текст (для
    // служебных символов), жирный курсив, цитата (курсив), выполненная задача
    // (приглушённый цвет), ссылка (цвет c(5)), зачёркнутый, подчёркнутый, ...
    specs.extend([(TRUE, U, U, 0.0, "", U, U), (U, TRUE, U, 0.0, "", U, U), (U, U, U, 0.0, CODE, c(3), c(2)), (TRUE, U, U, 9.0, CODE, lcol(), U), (U, U, TRUE, 0.0, "", U, U), (TRUE, TRUE, U, 0.0, "", U, U), (U, TRUE, U, 0.0, "", U, U), (U, U, U, 0.0, "", c(4), U), (U, U, U, 0.0, "", c(5), U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", U, U),
        (U, U, 0, 1.0, "", c(0), U), (U, U, U, base_pt() * 1.4, "", U, U), (U, U, U, 2.0, "", U, U)]); // строка таблицы: 1 пт цветом фона и НЕ скрытая (иначе после разворачивания раздела строки остаются в T_HIDE и схлопываются); первый символ ("|") крупнее и задаёт высоту строки, у разделителя - тонкую
    // Пять заготовок "жирный цветом плашки" - для заголовков callout.
    specs.extend((0..5).map(|k| (TRUE, U, U, 0.0, "", co_color(k) as isize, U)));
    // Формулы (шрифт Cambria Math), нижний/верхний индекс, ==выделение==
    // (тёмный текст 0x202020 на жёлтом фоне 0x3BEBFF - ЧТО МОЖНО МЕНЯТЬ: цвета
    // подсветки маркером, формат 0xBBGGRR), блок кода и метка чекбокса.
    specs.extend([(U, U, U, 0.0, "Cambria Math", U, U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", U, U), (U, U, U, 0.0, "", 0x202020, 0x3BEBFF), (U, U, U, 0.0, CODE, c(3), U), (U, U, U, 0.0, "", c(0), U)]); // по порядку T_MATH..T_CBMARK; T_MARK: тёмный текст на жёлтом; T_CB: блок кода (фон заливает decorate); T_CBMARK: цвет фона
    // Цикл: для каждой заготовки делаем копию шрифта и записываем в неё только
    // заданные свойства (жирность, цвет, размер, имя), остальное - "не менять".
    for (i, (b, it, h, sz, name, fc, bc)) in specs.into_iter().enumerate() {
        let mut t: isize = 0;
        c1(f, 7, ptr(&mut t)); // GetDuplicate
        // Reset(U): сбросить копию в состояние "ничего не задано".
        c1(t, 11, U); // Reset(tomUndefined)
        // Устанавливаем свойства: 21 жирный, 31 курсив, 27 скрыт, 25 цвет текста,
        // 19 цвет фона - но только если значение не U ("не менять").
        for (slot, v) in [(21, b), (31, it), (27, h), (25, fc), (19, bc)] { if v != U { c1(t, slot, v); } }
        // Размер шрифта (метод 47), если задан.
        if sz > 0.0 { cf(t, 47, sz); }
        // Имя шрифта: COM требует строку BSTR (SysAllocString), после вызова
        // её освобождаем (SysFreeString).
        if !name.is_empty() { let s = unsafe { SysAllocString(w(name).as_ptr()) }; c1(t, 37, s as isize); unsafe { SysFreeString(s) }; }
        // Зачёркивание (метод 53): база его выключает, T_DONE и T_STRIKE включают.
        if matches!(i, T_BASE | T_DONE | T_STRIKE) { c1(t, 53, if i == T_BASE { 0 } else { TRUE }); } // база сбрасывает и зачёркивание: иначе после снятия чекбокса/удаления ~~ оно остаётся // SetStrikeThrough: следующий за SetSpacing/GetStrikeThrough метод ITextFont (индекс по порядку tom.h, как и остальные)
        // Подчёркивание (метод 59): у ссылок и T_UNDER включено, у базы выключено.
        if matches!(i, T_BASE | T_LINK | T_UNDER) { c1(t, 59, (i != T_BASE) as isize); } // то же для подчёркивания // SetUnderline(tomSingle=1): индекс по порядку tom.h после SetSuperscript; не проверено на Windows
        // SetSubscript 55 / SetSuperscript 57: по порядку методов tom.h после SetStrikeThrough 53 (как 59 SetUnderline); не проверено на Windows. База сбрасывает оба.
        // Нижний (55) и верхний (57) индексы: база их сбрасывает.
        if matches!(i, T_BASE | T_SUB) { c1(t, 55, (i == T_SUB) as isize * TRUE); }
        if matches!(i, T_BASE | T_SUP) { c1(t, 57, (i == T_SUP) as isize * TRUE); }
        // Кладём новую заготовку в общий массив TPL, а старую (если была)
        // освобождаем (метод 2 = Release) - иначе утечка памяти.
        let old = TPL[i].swap(t, Relaxed);
        if old != 0 { c0(old, 2); }
    }
    // Освобождаем временные объекты (шрифт и диапазон).
    c0(f, 2); c0(r, 2);
}
// ===== para: отступы и интервал абзаца =====
// ЧТО делает: для абзацев в [s, e) задаёт левый отступ (left, в пунктах;
// для списков - "висячий": первая строка выше, остальные под текстом) и
// интервал после абзаца (after). Вызывается при оформлении списков,
// цитат, таблиц. ЧТО МОЖНО МЕНЯТЬ: числа left/after передаются из мест
// вызова (поищите para( ниже) - ими регулируются отступы списков и цитат.
// Абзацы [s, e): отступы в пунктах (ITextPara 42 SetIndents(первая строка ОТНОСИТЕЛЬНО левого, левый, правый)) и интервал после (45 SetSpaceAfter).
// ITextRange::GetPara - 20. left > 0 даёт "висячий" отступ: первая строка с нуля, остальные под текстом пункта. Индексы сверены с windows-docs-rs.
// Параметры: s - начало, e - конец диапазона (номера символов), left -
// левый отступ в пт, after - отступ после абзаца в пт.
fn para(s: usize, e: usize, left: f32, after: f32) {
    let (r, mut p) = (RNG.load(Relaxed), 0isize);
    c2(r, 28, s as isize, e as isize);
    c1(r, 20, ptr(&mut p));
    c3f(p, 42, if left > 0.0 { -left } else { 0.0 }, left, 0.0);
    cf(p, 45, after);
    cif(p, 43, 0, 0.0); // SetLineSpacing(tomLineSpaceSingle): сброс; у заголовка блока кода интервал задаёт hdr_line
    c0(p, 2);
}
// ===== hdr_line: высота строки с ```язык над блоком кода =====
// Делаем её выше обычной (1.9 от базового размера - ЧТО МОЖНО МЕНЯТЬ:
// число 1.9 в cif(p, 43, 3, base_pt() * 1.9)), чтобы в ней помещалась
// кнопка "копировать" и рисовалась поверх текста.
// Строка-заголовок блока кода (```язык) выше обычной, чтобы кнопка копирования целиком лежала внутри неё: заливка соседней строки не ложится на кнопку.
// ITextPara 43 SetLineSpacing(правило, пт); правило 3 = tomLineSpaceAtLeast. Индекс по порядку tom.h (между SetIndents 42 и SetSpaceAfter 45); не проверено на Windows.
fn hdr_line(s: usize, e: usize) {
    let (r, mut p) = (RNG.load(Relaxed), 0isize);
    c2(r, 28, s as isize, e as isize);
    c1(r, 20, ptr(&mut p));
    cif(p, 43, 3, base_pt() * 1.9);
    c0(p, 2);
}
// ===== fsize: изменить только размер шрифта у диапазона =====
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
// ===== fmt: применить заготовку k к диапазону [s, e) =====
// Главная функция оформления: fmt(начало, конец, T_BOLD) делает кусок
// жирным и т.п. Если e <= s (пусто), ничего не делает.
// Применить заготовку k к [s, e).
fn fmt(s: usize, e: usize, k: usize) { if e > s { c2(RNG.load(Relaxed), 28, s as isize, e as isize); c1(RNG.load(Relaxed), 19, TPL[k].load(Relaxed)); } }

// ===== set_editor_text: положить текст в редактор =====
// Заменяет весь текст поля. Переводы строк приводятся к \r (так хранит
// RichEdit), чтобы номера символов у нас и у него совпадали.
fn set_editor_text(s: &str) {
    // RichEdit хранит перевод строки как \r; приводим сами, чтобы наши индексы совпадали с его индексами 1:1.
    let t = w(&s.replace("\r\n", "\r").replace('\n', "\r"));
    send(EM_SETTEXTEX, &[0u32, CP_UTF16] as *const u32 as usize, t.as_ptr() as isize);
}

// ===== get_editor_text: прочитать весь текст из редактора =====
// Возвращает Vec<u16> (список 16-битных символов UTF-16). Сначала узнаём
// длину, затем читаем в буфер нужного размера.
// GT_RAWTEXT: текст ровно как в памяти, индексы гарантированно совпадают с индексами TOM и EM_*.
fn get_editor_text() -> Vec<u16> {
    let len = send(EM_GETTEXTLENGTHEX, &[GTL_NUMCHARS, CP_UTF16] as *const u32 as usize, 0).max(0) as usize;
    let mut buf = vec![0u16; len + 1];
    let gt = TextEx { cb: (buf.len() * 2) as u32, flags: GT_RAWTEXT, codepage: CP_UTF16, def_char: null(), used_def: null_mut() };
    let got = send(EM_GETTEXTEX, &gt as *const TextEx as usize, buf.as_mut_ptr() as isize).max(0) as usize;
    buf.truncate(got);
    buf
}

// ===== uniq: придумать свободное имя файла =====
// Если "заметка.md" занята - вернёт "заметка 2.md", "заметка 3.md"...
// Свободное имя в папке: "стем.расш", затем "стем 2.расш" и так далее.
fn uniq(d: &Path, stem: &str, ext: &str) -> PathBuf { (1..).map(|n| d.join(if n == 1 { format!("{stem}{ext}") } else { format!("{stem} {n}{ext}") })).find(|p| !p.exists()).unwrap() }
// ===== РАЗДЕЛ: ОДИН ЭКЗЕМПЛЯР ПРОГРАММЫ =====
// Атомарное сохранение: tmp рядом + rename (std на Windows делает MoveFileExW с REPLACE_EXISTING),
// sync_all до rename: иначе после сбоя питания можно получить пустой файл.
// Один экземпляр на корень заметок: повторный запуск (например, двойной клик по файлу) передаёт файл уже открытому окну и выходит. Корень опознаётся по хэшу, который окно отдаёт на WM_USER+1.
// root_id: число-"отпечаток" корневой папки заметок (хеш FNV-1a из её пути
// в нижнем регистре). По нему второй запуск понимает, что окно с ТАКОЙ ЖЕ
// папкой уже открыто.
fn root_id() -> isize { (ROOT.get().map_or(String::new(), |r| r.to_string_lossy().to_lowercase()).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)) >> 1) as isize }
// other_instance: ищет среди окон класса JotMainWindow окно, которое на
// сообщение 0x8001 отвечает тем же отпечатком. Вернёт его дескриптор или 0.
// Так двойной клик по файлу открывает его в уже запущенном Jot.
fn other_instance() -> isize {
    let (cls, mut h) = (w("JotMainWindow"), 0);
    loop {
        h = unsafe { FindWindowExW(0, h, cls.as_ptr(), null()) };
        let mut r = 0usize;
        if h == 0 || unsafe { SendMessageTimeoutW(h, 0x8001, 0, 0, 2, 500, &mut r) } != 0 && r as isize == root_id() { return h; } // SMTO_ABORTIFHUNG
    }
}
// ===== open_ext: открыть файл, присланный вторым запуском =====
// Открывает файл, выбирает его в дереве, разворачивает окно (если свёрнуто)
// и выводит вперёд.
// Файл, пришедший от второго запуска (WM_COPYDATA): открывается и выбирается в дереве, окно выходит вперёд.
fn open_ext(p: PathBuf) {
    if p.is_file() { open_file(p.clone()); let h = find_item(tmsg(0x110A, 0, 0), &p); if h != 0 { tmsg(0x110B, 9, h); } }
    unsafe { let m = MAIN.load(Relaxed); if IsIconic(m) != 0 { ShowWindow(m, 9); } SetForegroundWindow(m); }
}
// ===== disk_check: файл изменили снаружи? =====
// Вызывается, когда окно снова становится активным. Если время изменения
// файла на диске отличается от запомненного: при отсутствии ваших правок
// файл тихо перечитывается; при наличии - спрашивает, загрузить ли версию
// с диска. ЧТО МОЖНО МЕНЯТЬ: текст вопроса в ask(...) ниже.
// При возврате в окно: файл на диске изменили снаружи. Без правок в редакторе - тихо перечитываем (позиция и прокрутка сохраняются); с правками - спрашиваем.
fn disk_check() {
    // BUSY защищает от повторного входа (пока идёт вопрос, не спрашивать снова).
    static BUSY: AtomicBool = AtomicBool::new(false);
    // Берём путь открытой заметки; если ничего не открыто - выходим (else { return }).
    let Some(p) = CUR.lock().unwrap().clone() else { return };
    let m = mtime(&p);
    if m == 0 || m == MTIME.load(Relaxed) || BUSY.swap(true, Relaxed) { return; }
    let keep = send(EM_GETMODIFY, 0, 0) != 0 && !ask(&format!("«{}» изменён вне Jot. Загрузить версию с диска? Несохранённые правки будут потеряны.", p.file_name().unwrap_or_default().to_string_lossy()));
    if keep { MTIME.store(m, Relaxed); } else { // "Нет": остаёмся со своим текстом, он перезапишет файл при сохранении
        let (s, mut top) = (sel(), [0i32; 2]);
        send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
        *CUR.lock().unwrap() = None;
        send(EM_SETMODIFY, 0, 0);
        open_file(p);
        let n = get_editor_text().len();
        set_sel((s[0].max(0) as usize).min(n), (s[1].max(0) as usize).min(n));
        send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize);
    }
    BUSY.store(false, Relaxed);
}
// ===== write_atomic: безопасная запись файла =====
// Пишем во временный файл "<имя>.tmp", сбрасываем на диск и переименовываем
// поверх настоящего. Если что-то пошло не так, исходный файл остаётся целым
// (обычная запись сначала обрезает файл до нуля - при сбое можно потерять всё).
// Запись через временный файл рядом: сбой посреди записи оставляет прежний файл целым (fs::write сначала обрезает его). Файл ".tmp" не показывается деревом (только md/txt).
fn write_atomic(p: &Path, d: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut t = p.as_os_str().to_owned();
    t.push(".tmp");
    let t = PathBuf::from(t);
    // Замыкание, которое сразу вызываем: цепочка действий, где знак ? прерывает
    // её при первой ошибке: создать файл, записать, сбросить на диск, переименовать.
    let r = (|| { let mut f = std::fs::File::create(&t)?; f.write_all(d)?; f.sync_all()?; std::fs::rename(&t, p) })();
    if r.is_err() { let _ = std::fs::remove_file(&t); }
    r
}
// ===== MTIME / mtime: время изменения файла =====
// mtime(путь) - время последнего изменения в наносекундах (0 - не узнали).
// MTIME хранит то время, которое видели мы при последнем чтении/записи.
// Время изменения файла на диске, которое мы видели последним (при чтении и записи): расхождение при возврате в окно = файл изменили снаружи (синхронизация, другой редактор).
static MTIME: AtomicI64 = AtomicI64::new(0);
fn mtime(p: &Path) -> i64 { std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as i64) }
// ===== save_file: сохранить заметку (Ctrl+S и автосохранение) =====
// Берёт текст из редактора и записывает в файл заметки (через write_atomic).
fn save_file() {
    let text = String::from_utf16_lossy(&get_editor_text()).replace('\r', "\n");
    let cur = CUR.lock().unwrap().clone();
    // Куда сохранять: если заметка открыта - в её файл. Если ничего не открыто,
    // но вы уже набрали текст - создаём новую заметку "Новая заметка.md" в корне
    // (ЧТО МОЖНО МЕНЯТЬ: это имя в uniq(..., "Новая заметка", ".md")), чтобы
    // набранное не пропало. Если текста нет - ничего не делаем.
    let path = match cur {
        Some(p) => p,
        // Ничего не открыто, а текст набран: создаём заметку в корне, чтобы набранное не пропало (только чтение запрещало бы ввод и стилизацию через TOM).
        None if !text.trim().is_empty() => {
            let p = uniq(ROOT.get().unwrap(), "Новая заметка", ".md");
            *CUR.lock().unwrap() = Some(p.clone());
            title_sync();
            p
        }
        None => return,
    };
    // Пишем файл. При успехе: запоминаем время изменения, сбрасываем флаг
    // "изменено" и пишем в заголовок "сохранено"; при ошибке - окно с причиной
    // (ЧТО МОЖНО МЕНЯТЬ: тексты "сохранено" и "Не удалось сохранить").
    let r = write_atomic(&path, text.as_bytes());
    match r { Ok(()) => { MTIME.store(mtime(&path), Relaxed); send(EM_SETMODIFY, 0, 0); set_title("сохранено"); } Err(e) => error_box(&format!("Не удалось сохранить: {e}")) }
}

// ===== РАЗБОР MARKDOWN: ПОИСК РАЗМЕТКИ В ТЕКСТЕ =====
// Далее идут функции, которые ищут в тексте Markdown-разметку и применяют
// оформление. Текст здесь - &[u16]: список 16-битных кодов символов (например,
// 91 = "[", 93 = "]", 40 = "(", 41 = ")", 33 = "!", 92 = "\\", 60/62 = "<" / ">",
// 34 = кавычка). Параметры from/to - границы разбираемого куска.
//
// mark(): найти маркер из m одинаковых символов ch (например, "**" - два
// символа '*'), причём ровно такую серию: "***" не режется на "**" и "*".
// Маркер из m одинаковых символов ch в [from, to): ровно вся серия (``` не режется на `, *** не режется на ** и *).
fn mark(t: &[u16], from: usize, to: usize, ch: u16, m: usize) -> Option<usize> {
    (from..(to + 1).saturating_sub(m)).find(|&i| (0..m).all(|k| t[i + k] == ch) && (i == 0 || t[i - 1] != ch) && (i + m >= t.len() || t[i + m] != ch))
}

// ===== link_spans: найти ссылки =====
// Ищет [текст](адрес) и [[вики]]. Возвращает список четвёрок чисел: позиция
// "[", начало текста, конец текста, конец всей ссылки. Используется и для
// оформления, и для открытия по Ctrl+клику.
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
// ===== links: оформить ссылки =====
// Текст ссылки - цветом T_LINK (синий, с подчёркиванием), служебные части
// ([ ] ( ) адрес) прячем T_HIDE, если курсор не рядом (show = false).
// ЧТО МОЖНО МЕНЯТЬ: цвет ссылок - в THEMES (последний, 6-й цвет).
// Текст синий с подчёркиванием, служебные части скрыты вне курсора.
fn links(t: &[u16], from: usize, to: usize, show: bool) {
    for (i, a, b, e) in link_spans(t, from, to) { fmt(a, b, T_LINK); if !show { fmt(if i > from && t[i - 1] == 33 { i - 1 } else { i }, a, T_HIDE); fmt(b, e, T_HIDE); } } // "!" встраивания ![[файл]] скрывается вместе со скобками
}

// ===== auto_urls: адреса без скобок =====
// Находит http://, https:// и www.адрес в тексте; конец - пробел или < > ";
// знаки препинания в конце ( . , ; : ! ? ) ' ) в адрес не входят. Адреса
// внутри [текст](url) пропускаются - их уже обработал link_spans.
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
// ===== under: подчёркивание <u>текст</u> =====
// Подчёркивает текст между <u> и </u>, а сами теги прячет, пока курсор не рядом.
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
// ===== math: формулы \\( .. \\) и \\[ .. \\] =====
// Шрифт формулы (Cambria Math), _{..} - нижний индекс, ^{..} - верхний;
// служебные символы (\\( \\) _ ^ { } и команды \\text, \\mathrm) скрываются, пока
// курсор не рядом. Это упрощённое отображение, не настоящий LaTeX.
// Формулы \(..\) и \[..\]: шрифт формулы, _{..}/^{..} (или один символ) - нижний/верхний индекс через TOM; служебные символы скрыты вне каретки.
fn math(t: &[u16], from: usize, to: usize, show: bool) {
    let cmds: Vec<Vec<u16>> = ["\\text", "\\mathrm"].iter().map(|s| s.encode_utf16().collect()).collect();
    let hide = |a: usize, b: usize| if !show { fmt(a, b, T_HIDE); };
    let mut i = from;
    while i + 1 < to {
        if t[i] != 92 || !matches!(t[i + 1], 40 | 91) { i += 1; continue; }
        let close = if t[i + 1] == 40 { 41 } else { 93 };
        let Some(e) = (i + 2..to - 1).find(|&j| t[j] == 92 && t[j + 1] == close) else { break };
        fmt(i + 2, e, T_MATH);
        hide(i, i + 2); hide(e, e + 2);
        let mut j = i + 2;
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
        i = e + 2;
    }
}
// ===== РАЗБОР ТАБЛИЦ: cells и is_sep =====
// cells(): разобрать строку вида "| a | b |" на ячейки (без пробелов по краям).
// Возвращает None, если строка не похожа на строку таблицы (Option: есть
// результат или нет). Символ 124 - это "|".
// Строка таблицы "| a | b |": ячейки без краевых пробелов. Разделитель - все ячейки из "-" и ":".
fn cells(t: &[u16], a: usize, b: usize) -> Option<Vec<&[u16]>> {
    let e = (a..b).rev().find(|&i| t[i] != 32)? + 1;
    (e > a + 1 && t[a] == 124 && t[e - 1] == 124).then(|| t[a + 1..e - 1].split(|&c| c == 124).map(|c| {
        let st = c.iter().position(|&x| x != 32).unwrap_or(c.len());
        &c[st..c.iter().rposition(|&x| x != 32).map_or(st, |i| i + 1)]
    }).collect())
}
// is_sep(): строка-разделитель "|---|:--:|": все ячейки состоят только из
// "-" (код 45) и ":" (код 58).
fn is_sep(c: &[&[u16]]) -> bool { c.iter().all(|x| !x.is_empty() && x.iter().all(|&ch| ch == 45 || ch == 58)) }

// ===== runs: разбить текст ячейки на "прогоны" =====
// Ячейки таблицы рисуются программой вручную (не RichEdit), поэтому текст
// ячейки разбивается на куски с одинаковым оформлением. Run = (текст,
// флаги, адрес ссылки). Флаги складываются: 1 жирный, 2 курсив, 4 код,
// 8 ссылка, 16 зачёркнутый, 32/64 нижний/верхний индекс, 128 подчёркнутый,
// 256 выделение ==. Здесь та же Markdown-логика, что для обычного текста.
// Менять новичку не нужно; если хотите добавить новую разметку в ячейках -
// нужно добавить бит флага и ветку ниже (и обработку при рисовании).
// Прогон текста ячейки: (текст, флаги: 1 жирный, 2 курсив, 4 код, 8 ссылка, 16 зачёркнутый; адрес). Те же маркеры, что в тексте.
type Run = (Vec<u16>, u16, Option<String>); // 128 - <u>, 256 - ==
fn runs(s: &[u16], hdr: bool) -> Vec<Run> {
    // Переменные цикла: v - готовый список прогонов; cur - накапливаемый текст;
    // fl - текущие флаги; i - позиция; m - "внутри формулы".
    let (mut v, mut cur, mut fl, mut i, mut m): (Vec<Run>, Vec<u16>, u16, usize, bool) = (vec![], vec![], 0, 0, false); // m - внутри формулы \(..\)
    while i < s.len() {
        // c - текущий символ, k - сколько таких же символов подряд (чтобы отличить
        // * от ** и ***).
        let (c, k) = (s[i], s[i..].iter().take_while(|&&x| x == s[i]).count());
        // Ветки ниже: формулы \\( \\) в ячейке, команды \\text, фигурные скобки,
        // индексы ^ и _ - как в функции math().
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
        // Подчёркивание <u>...</u> в ячейке: тег включает/выключает флаг 128.
        if fl & 4 == 0 { if let Some(l) = ["<u>", "</u>"].iter().position(|p| String::from_utf16_lossy(&s[i..s.len().min(i + 4)]).starts_with(p)) {
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            fl ^= 128; i += 3 + l; continue;
        } }
        // Какой бит включает маркер: == (61,2) -> 256; ` -> 4 (код); * -> 2 (курсив),
        // ** -> 1 (жирный), *** -> 3 (оба); ~~ (126,2) -> 16 (зачёркнутый).
        let bit = match (c, k) { (61, 2) => 256, (96, _) => 4, (42, 1) => 2, (42, 2) => 1, (42, 3) => 3, (126, 2) => 16, _ => 0 };
        if bit != 0 && (fl & 4 == 0 || c == 96) { // внутри кода работает только закрывающая `
            if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
            fl ^= bit; i += k; continue;
        }
        // Ссылка [текст](адрес) в ячейке: превращается в прогон с флагом 8 и адресом.
        if c == 91 && fl & 4 == 0 {
            if let Some(&(_, a, b, e)) = link_spans(s, i, s.len()).first().filter(|x| x.0 == i) {
                if !cur.is_empty() { v.push((std::mem::take(&mut cur), fl, None)); }
                v.push((s[a..b].to_vec(), fl | 8, (s[i + 1] != 91).then(|| String::from_utf16_lossy(&s[b + 2..e - 1]))));
                i = e; continue;
            }
        }
        cur.push(c); i += 1;
    }
    // Остаток накопленного текста добавляется как последний прогон.
    if !cur.is_empty() { v.push((cur, fl, None)); }
    // Строка заголовка таблицы всегда жирная.
    if hdr { for r in &mut v { r.1 |= 1; } } // заголовок жирный поверх остального (*** в заголовке не снимает жирность)
    v
}

// ===== callout: плашки "> [!note] Заголовок" =====
// Определяет, входит ли строка в блок цитаты, у которого первая строка
// начинается с "> [!тип]". Возвращает номер вида (индекс в KINDS; 4 - если
// тип неизвестный) и признак "это первая строка блока".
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

// is_rule: строка из трёх и более одинаковых символов - * _  (горизонтальная
// линия). Коды: 45 "-", 42 "*", 95 "_".
// Строка-линия: три и более одинаковых "-", "*" или "_".
fn is_rule(l: &[u16]) -> bool { l.len() >= 3 && matches!(l[0], 45 | 42 | 95) && l.iter().all(|&c| c == l[0]) }
// ===== list_marker: маркер списка =====
// Если строка - пункт списка ("- ", "* ", "+ ", "1. ", "1) ", с чекбоксом
// "[ ] " / "[x] "), возвращает позицию, где начинается текст пункта. Иначе None.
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

// ===== inline: парные маркеры (**жирный**, *курсив*, `код`...) =====
// Находит пары маркеров в строке, оформляет содержимое заготовкой k, а сами
// маркеры прячет (если курсор не в этой строке, show = false).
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

// ===== ПОЛОЖЕНИЕ В ТЕКСТЕ =====
// sel(): текущее выделение [начало, конец] (если ничего не выделено -
// оба числа равны позиции каретки).
fn sel() -> [i32; 2] { let mut r = [0i32; 2]; send(EM_EXGETSEL, 0, r.as_mut_ptr() as isize); r }
// lines_key(): "ключ" строк выделения - номер первой и последней строки,
// упакованные в одно число. Нужен, чтобы понять, сменилась ли строка с
// кареткой (тогда надо поменять, где показана разметка).
fn lines_key(r: [i32; 2]) -> i64 {
    let (a, b) = (r[0].min(r[1]).max(0) as usize, r[0].max(r[1]).max(0) as usize);
    (send(EM_LINEFROMCHAR, a, 0) as i64) << 32 | send(EM_LINEFROMCHAR, b, 0) as i64
}
// eol(): позиция конца строки (символ 13 = \\r - разделитель абзацев в RichEdit).
fn eol(t: &[u16], from: usize) -> usize { (from..t.len()).find(|&i| t[i] == 13).unwrap_or(t.len()) }
// pstart(): начало абзаца, содержащего позицию c.
fn pstart(t: &[u16], c: usize) -> usize { t[..c.min(t.len())].iter().rposition(|&x| x == 13).map_or(0, |i| i + 1) } // начало абзаца с позицией c (абзацы разделены \r = 13)

// ===== БЛОКИ КОДА ```...``` =====
// Дальше идёт логика поиска блоков кода (ограждений ```). Unit - "единица
// стилизации": одна строка либо целый блок кода (начало, конец, и для
// блока - границы первой и последней строки). Правила: блок существует,
// только если есть закрывающий ```; пока его нет, строки остаются обычными.
// Блоки стилизации: (начало, конец, Some((конец первой строки, начало последней)) для блока кода ```...```).
// Блок есть, только если есть закрывающий ```: пока его нет, ничего не происходит (строки остаются обычными, без заливки).
// Кандидат в ограждение: строка начинается с ``` (возможно после пробелов), в хвосте нет обратных кавычек (иначе ```код``` - инлайн-код); "голый" - в хвосте только пробелы.
// Открывающий - любой кандидат, закрывающий - только голый. Кандидат с языком (```bash) при открытом блоке считается началом нового блока,
// а не закрытием: новый ``` не "крадёт" закрывающий у блоков ниже.
// Unit: (начало, конец, Some((конец первой строки, начало последней)) для блока кода).
type Unit = (usize, usize, Option<(usize, usize)>);
// lines_of: разбить текст на строки (начало, конец) по символу 13.
fn lines_of(t: &[u16]) -> Vec<(usize, usize)> {
    let (mut v, mut ls) = (vec![], 0);
    loop { let le = eol(t, ls); v.push((ls, le)); if le >= t.len() { break; } ls = le + 1; }
    v
}
// fences: найти строки, которые могут быть ограждением ``` (начинаются с
// трёх обратных кавычек, 96). Второе значение - "голая" ли строка
// (только ``` без языка), закрывать блок можно только голой.
fn fences(t: &[u16], lines: &[(usize, usize)]) -> Vec<(usize, bool)> {
    (0..lines.len()).filter_map(|i| { let (a, b) = lines[i]; { let o = m_at(t, a); (b >= o + 3 && t[o..o + 3] == [96, 96, 96] && !t[o + 3..b].contains(&96)).then(|| (i, t[o + 3..b].iter().all(|&c| c == 32))) } }).collect()
}
// ===== mkpairs: сопоставить открывающие и закрывающие ``` =====
// Старые пары переносятся через правки (сдвигом), новые кандидаты парятся
// по порядку; лишний нечётный - "сирота" без пары. Так набор одного ```
// не перестраивает все блоки ниже. Fx = список пар (начало открывающей,
// начало закрывающей).
// Пары ограждений ```: (начало открывающей строки, начало закрывающей); (o, o) - "сирота" (открывающий без пары). Пары запоминаются и
// сдвигом переносятся через правки: удаление одного ``` не переспаривает все блоки ниже, а набираемый ``` не "крадёт" закрывающий у чужих.
// Свободные кандидаты (новые и сироты) парятся по порядку; если их нечётно, одна лишняя строка - сирота: старая, иначе та, где была правка.
// Fx: список пар ограждений.
type Fx = Vec<(usize, usize)>;
fn mkpairs(t: &[u16], old: &[(usize, usize)], edit: Option<(usize, usize)>) -> Fx {
    let lines = lines_of(t);
    let cand = fences(t, &lines);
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
// ===== units: превратить текст в список "единиц" =====
// Каждая обычная строка - единица; блок кода от ``` до ``` - одна единица.
fn units(t: &[u16], st: &[(usize, usize)]) -> Vec<Unit> {
    let lines = lines_of(t);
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

// ===== dirty: что нужно перекрасить после правки =====
// Сравнивает старый и новый текст (общее начало и конец), находит
// изменившийся кусок и возвращает только затронутые единицы: те, что
// пересекаются с правкой и с прежним/новым выделением, плюс те, структура
// которых изменилась. full = true - перекрасить всё (при загрузке файла и
// смене темы). Это главный приём ускорения: не красить весь файл при
// каждой букве.
// Блоки для перекраски: пересекающие изменённый фрагмент и строки старого/нового выделения плюс те, которых не было в старом тексте
// (сменилась структура ```: иначе текст ниже остаётся окрашенным по-старому). Блоки после правки сопоставляются со старыми сдвигом на delta.
// Возвращает ещё и пары ограждений нового текста. full - весь документ (загрузка, смена темы).
// Вернёт (список единиц к перекраске, обновлённые пары ```).
fn dirty(old: &[u16], text: &[u16], sel: (usize, usize), psel: (usize, usize), pst: &[(usize, usize)], full: bool) -> (Vec<Unit>, Fx) {
    let n = text.len();
    let pre = text.iter().zip(old).take_while(|(a, b)| a == b).count();
    let suf = text[pre..].iter().rev().zip(old[pre..].iter().rev()).take_while(|(a, b)| a == b).count();
    let changed = n != old.len() || pre < n; // текст не менялся: только строки выделения
    let delta = n as isize - old.len() as isize;
    let map = |x: usize| if x < pre { Some(x) } else if x >= old.len() - suf { Some((x as isize + delta) as usize) } else { None }; // None: конец пары в изменённой зоне
    let st = mkpairs(text, &pst.iter().filter_map(|&(o, c)| Some((map(o)?, map(c)?))).collect::<Vec<_>>(), changed.then_some((pre, n - suf)));
    if full { return (units(text, &st), st); }
    let psel = (psel.0.min(n), psel.1.min(n));
    // Отдельные интервалы, а не их оболочка: клик далеко не перекрашивает всё между ними. Единицу с кареткой не трогаем, если выделение то же:
    // иначе правка вдали от каретки (клик по чекбоксу) прокручивала бы текст к ней.
    let mut iv = if sel != psel { vec![sel, psel] } else { vec![] };
    if changed { iv.push((pre, n - suf)); }
    let sh = |x: usize| if x >= n - suf { (x as isize - delta) as usize } else { x };
    if !changed { let st = pst.to_vec(); return (units(text, &st).into_iter().filter(|&(a, b, _)| iv.iter().any(|&(x, y)| a <= y && b >= x)).collect(), st); }
    let known: HashSet<_> = units(old, pst).into_iter().map(|(a, b, f)| (a, b, f.is_some())).collect();
    (units(text, &st).into_iter().filter(|&(a, b, f)| iv.iter().any(|&(x, y)| a <= y && b >= x) || !known.contains(&(sh(a), sh(b), f.is_some()))).collect(), st)
}

// ===== restyle: ГЛАВНАЯ ФУНКЦИЯ ОФОРМЛЕНИЯ ТЕКСТА =====
// Вызывается после каждого изменения текста/выделения (с задержкой). Берёт
// единицы из dirty(), сбрасывает их оформление заготовкой T_BASE и красит
// заново: заголовки, списки, цитаты, код, ссылки, таблицы и т.д. Здесь
// собраны правила "как выглядит Markdown". (Продолжение функции идёт в
// следующей части файла.)
// Перестилизация только затронутого окна: изменённый фрагмент + строки старого и нового выделения (full - весь документ).
// Формат вставленного Enter'ом текста наследуется от соседа, поэтому окно сбрасывается заготовкой T_BASE и красится заново.
// ROWH: запомненные высоты строк таблиц (позиция -> высота в пикселях).
// UNITK: "отпечаток" каждого абзаца (текст + показана ли разметка), с
// которым он уже оформлен - если не изменился, абзац пропускается.
static ROWH: LazyLock<Mutex<HashMap<usize, u32>>> = LazyLock::new(Default::default);
static UNITK: LazyLock<Mutex<HashMap<usize, u64>>> = LazyLock::new(Default::default); // абзац (начало) -> отпечаток (текст, показана ли разметка), с которым он уже оформлен
fn restyle(full: bool) {
    // Сначала проверяем: если RichEdit ещё не готов (DOC == 0) или перестилизация
    // уже идёт (IN_RESTYLE) - выходим, чтобы не было рекурсии.
    if DOC.load(Relaxed) == 0 || IN_RESTYLE.swap(true, Relaxed) { return; }
    // --- restyle: подготовка ---
    // rich - окно редактора; tb - вспомогательные данные таблиц (создаются
    // лениво, только если в тексте есть таблица); av - доступная ширина для
    // картинок и таблиц.
    let (rich, mut tb, av) = (RICH.load(Relaxed), None::<Tb>, avail(RICH.load(Relaxed)));
    // Запоминаем прокрутку, чтобы вернуть её, если RichEdit "уедет" к каретке.
    let mut top = [0i32; 2]; // прокрутка в пикселях (POINT): точнее строк, когда высоты строк разные
    send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
    // Выключаем запись в историю отмены (стилизация не должна в неё попадать).
    undo_ctl(TOM_SUSPEND);
    // Freeze ("заморозка"): пока RichEdit заморожен, он не перерисовывается -
    // вся пачка изменений оформления покажется одним кадром, без мерцания.
    // Разморозка (Unfreeze) - в конце функции.
    let mut frozen: i32 = 0; // ITextDocument::Freeze(long *): здесь именно 4 байта
    c1(DOC.load(Relaxed), 18, ptr(&mut frozen)); // Freeze: одно обновление экрана на всю пачку
    // Выключаем уведомления EN_CHANGE/EN_SELCHANGE на время работы, чтобы наши
    // же изменения не запускали стилизацию снова.
    send(EM_SETEVENTMASK, 0, 0);
    // Запоминаем флаг "документ изменён", чтобы стилизация не пометила файл
    // изменённым (иначе при закрытии спрашивало бы о сохранении).
    let was_modified = send(EM_GETMODIFY, 0, 0);
    // dpi - масштаб экрана (96 = 100%, 144 = 150%): размеры в пикселях
    // пересчитываются под него.
    let dpi = unsafe { GetDpiForWindow(RICH.load(Relaxed)) }.max(96) as f32;
    // Берём выделение (s), весь текст (text), его длину (n), и границы выделения
    // lo (меньшая) и hi (большая).
    let s = sel();
    let text = get_editor_text();
    let n = text.len();
    let (lo, hi) = (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize);
    // in_tbl: стоит ли каретка в строке таблицы.
    let in_tbl = { let ps = pstart(&text, lo); cells(&text, ps, eol(&text, ps)).is_some() }; // каретка в строке таблицы (in_table_row тут не годится: замок PREV уже наш)
    // prev - снимок прошлой стилизации (замок на общей памяти PREV).
    // same = текст не менялся (клик, смена выделения).
    let mut prev = PREV.lock().unwrap();
    let (plo, phi) = (prev.1, prev.2);
    let same = text == prev.0; // текст не менялся (клик, смена выделения)
    // tspan - строки таблиц, которые мы перекрасили в этом проходе.
    // stale - участки, скрытые свёрткой заголовков, которая изменилась.
    let mut tspan: Vec<(usize, usize)> = vec![]; // строки таблиц, перестилизованные в этом проходе
    let mut stale: Vec<(usize, usize)> = vec![]; // участки, спрятанные свёрткой, которая изменилась или перестала действовать (убрали "#", сменился уровень): их формат сбрасывается, иначе текст остаётся скрытым навсегда
    // --- шаг: свёрнутые разделы ---
    // Если пользователь свернул заголовок (скрыл раздел), позиции свёрнутых
    // разделов должны ехать вместе с текстом при правках выше. Здесь мы
    // сдвигаем их и проверяем, что раздел ещё существует.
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
        // Оставляем в списке свёрнутых только те, которые остались действительными.
        let mut k = keep.into_iter();
        f.retain(|_| k.next().unwrap_or(true));
    }
    // --- шаг: что красить ---
    // todo - список единиц (строк/блоков кода), которые нужно перекрасить.
    let (mut todo, st) = dirty(&prev.0, &text, (lo, hi), (prev.1, prev.2), &prev.3, full);
    if !stale.is_empty() { let (all, mut have) = (units(&text, &st), todo.iter().map(|u| u.0).collect::<HashSet<usize>>()); for (a, b) in stale { for u in all.iter().filter(|u| u.0 <= b && u.1 >= a) { if have.insert(u.0) { todo.push(*u); } } } }
    // Если изменилась строка таблицы - перекрашиваем и всю её группу (соседние
    // строки той же таблицы), потому что ширины столбцов общие.
    if !full && !same { // изменилась строка таблицы: ширины столбцов и высоты меняются у всей группы (при смене одной лишь ячейки - только у строк старого и нового выделения)
        let all = units(&text, &st);
        let mut have: HashSet<usize> = todo.iter().map(|u| u.0).collect();
        for &(a, _, _) in todo.clone().iter().filter(|u| u.2.is_none()) {
            let prev_start = if a > 0 { pstart(&text, a - 1) } else { a };
            for n in [a, prev_start, eol(&text, a) + 1] {
                if n >= text.len() || cells(&text, n, eol(&text, n)).is_none() { continue; }
                for r in table_group(&text, n) { if have.insert(r.0) { if let Some(u) = all.iter().find(|u| u.0 == r.0 && u.2.is_none()) { todo.push(*u); } } }
            }
        }
    }
    // Берём замки на кэши высот строк таблиц (ROWH) и отпечатков абзацев (UNITK);
    // при изменении текста их очищаем (они верны только для прежнего текста).
    let mut rowh = ROWH.lock().unwrap(); // высоты уже оформленных строк таблиц (начало абзаца -> размер): верны, пока текст прежний; полная перестилизация (свёртка, ширина окна) пересоздаёт
    let mut unitk = UNITK.lock().unwrap();
    if full || !same { rowh.clear(); unitk.clear(); }
    // Создаём диапазон RNG: через него fmt/para применяют оформление. Он живёт
    // только до конца этого прохода.
    RNG.store(new_range(), Relaxed);
    // Новый файл: заготовка T_BASE ложится на весь документ одним вызовом, и простые абзацы (большая часть) пропускаются: десятки тысяч вызовов TOM на 1.5 МБ текста подвешивали окно.
    // --- шаг: запоминаем видимые строки таблиц и линий ---
    // Чтобы не перерисовывать то, что не менялось, запоминаем положение видимых
    // строк таблиц (trows) и их высоту на экране (ys). Только видимые: узнавать
    // положение далёкого символа заставляет RichEdit сверстать весь документ -
    // на большом файле это секунды.
    // Видимые строки таблиц и их положение до правок формата. Только видимые: pos() далёкого символа заставляет RichEdit сверстать весь документ (на большом файле - секунды на каждый клик).
    let (mut trows, mut ys) = (vec![], vec![]);
    if !full && same {
        let (mut r0, mut c) = ([0i32; 4], [0i32; 2]);
        unsafe { GetClientRect(rich, &mut r0); }
        c[1] = r0[3];
        let v0 = send(EM_LINEINDEX, send(EM_GETFIRSTVISIBLELINE, 0, 0).max(0) as usize, 0).max(0) as usize;
        let v1 = send(EM_CHARFROMPOS, 0, c.as_ptr() as isize).max(0) as usize;
        let mut a = pstart(&text, v0.min(n));
        while a < n && a <= v1 { let e = eol(&text, a); if cells(&text, a, e).is_some() || is_rule(&text[a..e]) { trows.push((a, e)); ys.push(pos(a).1); } a = e + 1; }
    }
    // ===== ГЛАВНЫЙ ЦИКЛ ОФОРМЛЕНИЯ =====
    // Для каждой единицы todo: us - начало, ue - конец, fence - данные блока
    // кода (если это он). show = true, если курсор в этой единице (тогда
    // разметка видна: **, #, [ ] и т.д.), иначе служебные символы скрываются.
    // Ветки по порядку: строка таблицы, ранее оформленный абзац (пропуск),
    // блок кода, картинка, горизонтальная линия, заголовок #, цитата/callout,
    // чекбокс, затем инлайн-разметка (код, жирный, курсив...), ссылки, формулы,
    // списки.
    for (us, ue, fence) in todo {
        let show = READ.load(Relaxed) || lo <= ue && hi >= us; // разметка видна, если блок пересекается с выделением
        // ue1 - конец абзаца включая символ перевода строки.
        let ue1 = (ue + 1).min(n); // конец абзаца включительно
        // Строка таблицы - до сброса в T_BASE (11 пт) и абзаца: иначе высота строк прыгает при каждом клике рядом с таблицей (быстрый путь из 0.rs)
        // --- ветка: строка таблицы ---
        // Таблицы рисует decorate (программа сама), поэтому в RichEdit текст строки
        // делаем мелким (T_TINY) и невидимым; высоту строки задаёт первый символ.
        // Если каретка внутри строки (show) и это разделитель - показываем сырой текст.
        if let Some(c) = cells(&text, us, ue) {
            // Запоминаем, что эту строку таблицы мы красили (чтобы потом перерисовать).
            tspan.push((us, ue)); // строку таблицы рисует decorate, в том числе при правке (ячейка с кареткой рисуется исходным текстом); сырой остаётся только строка-разделитель
            if show && is_sep(&c) { fmt(us, ue1, T_BASE); fmt(us, ue, T_CODE); } else {
                if is_sep(&c) { fmt(us, ue1, T_TINY); fmt(us, us + 1, T_SEP); } else { // высоту строки задаёт первый символ: знак конца абзаца RichEdit в высоту строки с текстом не включает
                    // table_fit - подбирает ширины столбцов; hp - итоговая высота строки в пунктах:
                    // (число строк внутри ячеек * размер шрифта) + поля TV_PAD сверху и снизу.
                    // ЧТО МОЖНО МЕНЯТЬ: TV_PAD (в начале файла) - высота строк таблицы.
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
        // --- ветка: пропуск уже оформленного абзаца ---
        // key - отпечаток текста абзаца (хеш FNV-1a) плюс признак "разметка видна".
        // Если в UNITK такой же отпечаток - абзац уже оформлен, RichEdit не трогаем
        // (любая правка формата вызывает его перекладку и дёрганье). sd - нужно ли
        // различать "показана/скрыта" разметка: только для строк, где есть служебные
        // символы # > * ` ~ = [ < $ ! _ | \\ .
        // Абзац уже оформлен для этого текста и этого вида (разметка показана/скрыта): не трогаем RichEdit. Формат "то же самое" он всё равно считает правкой, а правки под Freeze
        // он при Unfreeze перерисовывает единым куском от самой верхней до самой нижней - так клик выше или ниже таблицы перерисовывал всё между старой и новой позицией.
        // Показ разметки важен только у абзацев, где она есть: у простого текста вид при каретке и без неё один и тот же.
        let line = &text[us..ue];
        let sd = show && (fence.is_some() || line.iter().any(|&c| c < 128 && b"#>*`~=[<$!_|\\".contains(&(c as u8))) || is_rule(line)); // ограждение кода: разметка (```) есть всегда
        let key = line.iter().fold(sd as u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100_0000_01B3));
        if unitk.get(&us) == Some(&key) { continue; }
        unitk.insert(us, key);
        // Сброс абзаца в базовый вид, затем красим заново. Отступы абзаца тоже
        // обнуляем (они наследуются от соседей при Enter).
        fmt(us, ue1, T_BASE);
        para(us, ue1, 0.0, 0.0); // абзац тоже сбрасываем: отступ/интервал наследуются от соседа при Enter
        // --- ветка: блок кода ``` ---
        // Весь блок - моноширинным шрифтом (T_CB); язык после ``` остаётся видимым
        // (T_INFO); сами ``` скрываем, когда курсор вне блока; первая строка делается
        // выше (hdr_line) под кнопку "копировать". Фон блока заливает decorate.
        if let Some((first_le, last_ls)) = fence {
            let o = m_at(&text, us); // ограждение может стоять после пробелов (блок внутри пункта списка из чата)
            fmt(us, ue, T_CB);
            fmt(o + 3, first_le, T_INFO); // язык (bash, python...) остаётся видимым
            if !show { fmt(us, o + 3, T_HIDE); fmt(last_ls, ue, T_HIDE); }
            hdr_line(us, (first_le + 1).min(n));
            continue;
        }
        // --- ветка: картинка ![[файл.png]] ---
        // Картинку рисует decorate под строкой ссылки. Здесь только резервируем
        // место: интервал после абзаца = высота картинки + 6 пикселей (в пунктах).
        // Если курсора нет, строка ссылки сжимается до 1 пт.
        if let Some((tg, rw, rh)) = img_ref(&text, us, ue) && let Some(p) = img_find(&tg) && let Some((_, ih, _)) = img_load(&p, av, rw, rh) { // картинку рисует decorate в промежутке после строки; текст ссылки виден над ней при каретке
            if !show { fmt(us, ue, T_TINY); } // скрытая ссылка - строка в 1 пт, над картинкой пустого места нет
            para(us, ue1, 0.0, (ih + 6) as f32 * 72.0 / dpi);
            continue;
        }
        // --- ветка: горизонтальная линия --- (три и более "-", "*", "_")
        // Линию рисует decorate; здесь задаём высоту строки (как у таблиц).
        if is_rule(&text[us..ue]) { // линию рисует decorate; высоту задаёт первый символ (как у таблиц)
            tspan.push((us, ue)); // перестилизована: validate её не трогает
            if !show { fmt(us, ue, T_TINY); fmt(us, us + 1, T_ROW); }
            continue;
        }
        // --- ветка: заголовок # ---
        // hashes - сколько # в начале строки (1..6) - уровень заголовка. Текст
        // заголовка красим заготовкой T_H + уровень-1, символы # и пробел скрываем,
        // когда курсор вне строки.
        let hashes = (us..ue).take_while(|&i| text[i] == 35).count();
        let mut body = us;
        if (1..=6).contains(&hashes) && us + hashes < ue && text[us + hashes] == 32 {
            body = us + hashes + 1;
            fmt(body, ue, T_H + hashes - 1);
            if !show { fmt(us, body, T_HIDE); }
        }
        // --- ветка: цитата "> текст" и callout "> [!тип] Заголовок" ---
        // Маркер "> " скрыт вне курсора; цитата - приглушённый курсив (T_QUOTE);
        // у callout заголовок - жирный цветом вида (T_CO + номер вида из KINDS).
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
        // --- ветка: чекбокс "- [ ] задача" / "- [x] готово" ---
        // Если задача выполнена, её текст приглушается и зачёркивается (T_DONE).
        // Вне курсора "- " скрыт, а "[ ]" красится цветом фона (T_CBMARK), на его месте
        // decorate рисует квадратик-чекбокс.
        else if let Some(m) = task_at(&text, body, ue) {
            if text[m + 3] != 32 { fmt(m + 6, ue, T_DONE); } // выполненный: приглушён и зачёркнут
            if !show { fmt(m, m + 2, T_HIDE); fmt(m + 2, m + 5, T_CBMARK); } // "- " скрыт, "[ ]" невидим (цвет фона), квадрат рисует decorate
            body = m + 6;
        }
        // --- инлайн-разметка в тексте абзаца ---
        // Для каждой пары маркеров вызывается inline(...): код ` (три варианта
        // по числу кавычек), ***жирный курсив***, **жирный**, *курсив*, ~~зачёркнутый~~,
        // ==выделение==. Коды символов: 96 "`", 42 "*", 126 "~", 61 "=". ЧТО МОЖНО МЕНЯТЬ:
        // чтобы, например, отключить зачёркивание, закомментируйте соответствующую
        // строку (поставьте // в начале строки с (126, 2)).
        for m in [3, 2, 1] { inline(&text, body, ue, show, (96, m), T_CODE); } // `код`, ``код``, ```код```
        inline(&text, body, ue, show, (42, 3), T_BI); // ***жирный курсив***
        inline(&text, body, ue, show, (42, 2), T_BOLD); // **жирный**
        inline(&text, body, ue, show, (42, 1), T_ITALIC); // *курсив*
        inline(&text, body, ue, show, (126, 2), T_STRIKE); // ~~зачёркнутый~~
        inline(&text, body, ue, show, (61, 2), T_MARK); // ==выделение==
        // Дальше: ссылки [текст](адрес), голые адреса (auto_urls), подчёркивание
        // <u>, формулы и отступы списков (висячий отступ по ширине маркера, интервал
        // между пунктами 3.0 пт - ЧТО МОЖНО МЕНЯТЬ: число 3.0 в para(...) ниже).
        links(&text, body, ue, show);
        for (a, e) in auto_urls(&text, body, ue) { fmt(a, e, T_LINK); }
        under(&text, body, ue, show);
        math(&text, body, ue, show);
        if let Some(m) = list_marker(&text, us, ue) { // висячий отступ по реальной ширине "- " / "1. " и интервал между пунктами
            para(us, ue1, (pos(m).0 - pos(us).0) as f32 * 72.0 / dpi, 3.0);
        }
    }
    // --- шаг: скрываем свёрнутые разделы ---
    // Делается ПОСЛЕ покраски (покраска сбрасывает формат). Проверяем, что
    // свёрнутые заголовки ещё существуют, и прячем (T_HIDE) их содержимое.
    { // свёрнутые разделы скрываются после перекраски блоков (она сбрасывает формат); до освобождения диапазона RNG: fmt работает через него (без этого был вызов по нулевому указателю и вылет)
        let mut fl = FOLD.lock().unwrap();
        fl.retain(|&o| o < n && (o == 0 || text[o - 1] == 13) && head_level(&text, o) > 0);
        for &o in fl.iter() { if let Some((a, b)) = fold_range(&text, o) { fmt(a, b, T_HIDE); } }
    }
    // Освобождаем диапазон RNG (после этого fmt/para вызывать нельзя - это раньше
    // приводило к вылету по нулевому указателю).
    c0(RNG.swap(0, Relaxed), 2);
    if let Some(b) = &tb { tb_free(rich, b); }
    // Обновляем список блоков кода и сохраняем снимок (текст, выделение, пары ```)
    // для следующего вызова. drop(prev) отпускает замок до разморозки.
    if !same { *FENCES.lock().unwrap() = units(&text, &st).into_iter().filter(|u| u.2.is_some()).map(|u| (u.0, u.1)).collect(); }
    *prev = (text, lo, hi, st);
    drop(prev); // отпускаем до Unfreeze: перерисовка зовёт decorate, а он при занятом замке ничего не рисует
    // Возвращаем прежний флаг "изменено" (стилизация - не правка пользователя).
    send(EM_SETMODIFY, was_modified as usize, 0);
    // Смена шрифта/скрытие маркеров в строке с кареткой оставляет курсор нарисованным на старом месте (ввод при этом идёт верно).
    // Переустановка той же позиции обновляет отрисовку. Только для пустого выделения и не при полной перекраске (там каретка может быть вне экрана).
    // Не при клике по чекбоксу вдали от каретки: EXSETSEL прокручивает к ней, поэтому только если каретка видна.
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    let reset_caret = !full && !in_tbl && lo == hi && (0..rc[3]).contains(&pos(lo).1); // в таблице родная каретка скрыта: переустановка прокрутила бы к 1-пт тексту
    // Снова включаем уведомления об изменениях.
    send(EM_SETEVENTMASK, 0, ENM_EVENTS);
    // Если RichEdit прокрутил к каретке из-за правок формата (каретка вне экрана), возвращаем верх ещё до Unfreeze: иначе первый кадр рисуется со сдвигом, а второй после возврата - это и было дёрганьем.
    let mut mid = [0i32; 2];
    send(EM_GETSCROLLPOS, 0, mid.as_mut_ptr() as isize);
    if !full && mid != top { send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize); }
    // Unfreeze: размораживаем RichEdit - он перерисуется одним махом. Дальше
    // (при необходимости) переустанавливаем каретку и возвращаем прокрутку,
    // чтобы не было "дёрганья".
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
    // --- шаг: подавляем лишнюю перерисовку ---
    // Строки таблиц/линий, которые мы не трогали и которые не сдвинулись, на
    // экране уже верны. ValidateRect говорит Windows "эту область не перерисовывай".
    for (&(a, _), &y0) in trows.iter().zip(&ys) { // строка не менялась и не сдвинулась: пиксели на экране верны
        if tspan.iter().any(|t| t.0 == a) || pos(a).1 != y0 { continue; }
        let r = [0, y0, 32767, line_rect(a)[3]];
        if r[3] > y0 && y0 < rc[3] { unsafe { ValidateRect(rich, &r); } }
    }
    // Если перекрашивали весь документ - перерисовать всё окно. Иначе
    // перерисовываем только нужные полосы: строки выделения (старого и нового) и
    // каждую перекрашенную строку таблицы (InvalidateRect = "эта область устарела").
    if full { unsafe { InvalidateRect(rich, null(), 0); } } else {
        // Отдельные прямоугольники: строки нового выделения, строки старого и каждая перестилизованная строка таблицы. Общая оболочка от старой каретки до новой
        // перерисовывала всё между ними (несколько строк таблицы или таблицу целиком при клике за её пределами).
        let rr = |a: usize, b: usize| [0, pos(a.min(n)).1, 32767, line_rect(b.min(n))[3]];
        let mut inv = vec![rr(lo, hi), rr(plo, phi)];
        for &(a, b) in &tspan { inv.push(rr(a, b)); }
        for r in inv { unsafe { InvalidateRect(rich, &r, 0); } }
    }
    // Включаем обратно историю отмены; запоминаем строки выделения; снимаем
    // флаги "идёт стилизация" и "нужна стилизация".
    undo_ctl(TOM_RESUME);
    LAST_LINES.store(lines_key(s), Relaxed);
    DIRTY.store(false, Relaxed);
    IN_RESTYLE.store(false, Relaxed);
}

// ===== СЛЕДУЮЩИЙ КУСОК: запуск стилизации (продолжение ниже) =====
// Вызывать при любом изменении текста/выделения. Пока зажата левая кнопка мыши (выделение), стилизацию откладываем до отпускания таймером.
// Каретка в строке таблицы живёт только между первой и последней вертикальной чертой: текст за последней чертой ломал строку (она переставала быть строкой таблицы).
// ==========================================================================
//  ЧАСТЬ 2 из 4: каретка в таблицах, рисование таблиц, ссылки, буфер обмена
// ==========================================================================
// ===== clamp_row_caret: каретка не выходит за края строки таблицы =====
// Строка таблицы выглядит как "| a | b |". Если каретка (мигающая черта
// ввода) оказалась левее первой или правее последней вертикальной черты
// (код 124 = "|"), возвращаем её внутрь. Это нужно, чтобы нельзя было
// набрать текст вне таблицы и сломать строку.
fn clamp_row_caret() {
    let s = sel();
    if s[0] != s[1] || !in_table_row() { return; }
    let (t, c) = (get_editor_text(), s[0] as usize);
    let ps = pstart(&t, c);
    let row = &t[ps..eol(&t, ps)];
    let (Some(f), Some(l)) = (row.iter().position(|&x| x == 124), row.iter().rposition(|&x| x == 124)) else { return };
    if l > f && c > ps + l { set_sel(ps + l, ps + l); } else if c <= ps + f { set_sel(ps + f + 1, ps + f + 1); }
}
// ===== sync_caret: прячем настоящую каретку RichEdit в таблице =====
// В строках таблицы настоящая каретка стоит в скрытом 1-пт тексте, а
// видимую рисуем сами (decorate). Иначе мигали бы две каретки.
// В строке таблицы родную каретку RichEdit прячем: она стоит в скрытом 1-пт тексте, а настоящую рисует оверлей (две каретки мигали вместе).
static CARETOFF: AtomicBool = AtomicBool::new(false);
fn sync_caret() {
    let t = in_table_row();
    if CARETOFF.swap(t, Relaxed) != t { unsafe { if t { HideCaret(RICH.load(Relaxed)); } else { ShowCaret(RICH.load(Relaxed)); } } }
}
// ===== cell_key: "адрес" ячейки с кареткой =====
// Число, которое меняется при переходе каретки в другую ячейку/строку
// таблицы (0 - каретка не в таблице). По нему решаем, нужна ли перерисовка.
// Активная ячейка: строка и номер столбца. Перестилизация в таблице нужна только при смене ячейки или текста, а не при каждом уведомлении о выделении.
static CELLK: AtomicUsize = AtomicUsize::new(0);
fn cell_key() -> usize {
    let Ok(p) = PREV.try_lock() else { return 0 };
    let (t, c) = (&p.0, (sel()[0].max(0) as usize).min(p.0.len()));
    let ps = pstart(&t, c);
    if cells(t, ps, eol(t, ps)).is_none() { return 0; }
    ps * 64 + t[ps..c].iter().filter(|&&x| x == 124).count().min(62) + 1
}
// ===== update: что делать после изменения текста или выделения =====
// Вызывается из оконной процедуры при уведомлениях RichEdit. Порядок:
// 1) удержать каретку внутри строки таблицы, 2) спрятать/показать родную
// каретку, 3) если левая кнопка мыши зажата (идёт выделение) - отложить
// работу таймером №1 на 30 мс (ЧТО МОЖНО МЕНЯТЬ: 30 в SetTimer), 4) иначе
// при необходимости вызвать restyle(false) - перестилизацию.
fn update() {
    if IN_RESTYLE.load(Relaxed) { return; }
    clamp_row_caret();
    sync_caret();
    if unsafe { GetKeyState(1) } < 0 { unsafe { SetTimer(MAIN.load(Relaxed), 1, 30, 0); } return; } // VK_LBUTTON = 1
    let (r, k) = (sel_range(), cell_key());
    let ranged = PREV.try_lock().is_ok_and(|p| (p.1, p.2) != r && (r.0 != r.1 || p.1 != p.2)); // выделение (в т.ч. найденное) в таблице красит decorate
    if DIRTY.load(Relaxed) || ranged || lines_key(sel()) != LAST_LINES.load(Relaxed) || CELLK.swap(k, Relaxed) != k { restyle(false); } // сдвиг каретки в другую ячейку меняет активную ячейку
}

// ===== РИСОВАНИЕ ПОВЕРХ RichEdit (оверлей) =====
// RichEdit не умеет рисовать заливку абзаца, сетку таблиц, квадратики
// чекбоксов, поэтому программа после отрисовки RichEdit дорисовывает это
// сама (функция decorate дальше по файлу). Рисуются только видимые строки.
//
// rect(): залить прямоугольник цветом c. Параметры: dc - "холст" окна,
// x, y - левый верхний угол, wd, h - ширина и высота (пиксели), c - цвет
// 0x00BBGGRR. Кисть создаётся и удаляется внутри (иначе утечка ресурсов).
// Рисование поверх RichEdit после его WM_PAINT: полоса слева у цитат и квадратик с галкой на месте "[ ]" у чекбоксов.
// Заливку и границы абзаца RichEdit не рисует (документация PARAFORMAT2: shading хранится, но не отображается), поэтому рисуем сами.
// Только видимые строки; строки с выделением показывают исходную разметку и не трогаются. Не проверено на Windows.
fn rect(dc: isize, x: i32, y: i32, wd: i32, h: i32, c: u32) {
    let b = unsafe { CreateSolidBrush(c) };
    unsafe { FillRect(dc, &[x, y, x + wd, y + h], b); DeleteObject(b); }
}
// line_rect(i): прямоугольник строки, где находится символ i (в координатах
// окна). Нижняя граница - верх следующей строки.
// Прямоугольник строки с символом i (клиентские координаты, ширина с запасом).
fn line_rect(i: usize) -> [i32; 4] { let y = pos(i).1; let nx = send(EM_LINEINDEX, send(EM_LINEFROMCHAR, i, 0) as usize + 1, 0); [0, y, 32767, if nx > 0 { pos(nx as usize).1 } else { y + 40 }] }
// pos(i): где на экране (x, y в пикселях) находится символ номер i.
// Осторожно: для далёкого символа RichEdit вынужден сверстать весь документ,
// это медленно на больших файлах - поэтому в коде вызывается только для
// видимых строк.
fn pos(i: usize) -> (i32, i32) { let mut p = [0i32; 2]; send(EM_POSFROMCHAR, p.as_mut_ptr() as usize, i as isize); (p[0], p[1]) }
// ===== ТАБЛИЦЫ: ОБЩАЯ СХЕМА =====
// RichEdit не умеет сетку и выравнивание столбцов, поэтому: 1) текст строки
// таблицы в RichEdit делается мелким и скрытым, 2) высоту строки задаёт
// первый символ, 3) саму таблицу (рамки, ячейки, жирный/ссылки в ячейках)
// рисует decorate. Расчёт ширин столбцов делает table_fit - его используют
// и restyle (для высоты), и decorate (для рисования), поэтому результаты
// совпадают. Группа - подряд идущие строки таблицы.
// Таблицы: RichEdit не умеет ни сетку, ни выравнивание столбцов, ни жирный/ссылки в ячейках, поэтому рисуем сами поверх скрытых строк.
// Группа = подряд идущие строки таблицы. Столбцы вписываются в ширину окна (широкие сжимаются), текст ячейки переносится по словам, "<br>" - явный перенос.
// Высоту строки задаёт размер первого символа строки (restyle), decorate рисует по тем же расчётам: оба зовут table_fit.
// Grp: данные группы строк таблицы: список строк (начало, конец, это
// разделитель?), ширины столбцов в пикселях, число текстовых строк в каждой.
type Grp = (Vec<(usize, usize, bool)>, Vec<i32>, Vec<usize>); // строки группы (начало, конец, разделитель?), ширины столбцов, число строк текста у каждой
// Tb - "рабочее место" расчёта таблиц: холст для измерения текста (dc),
// размер шрифта в пикселях (px), горизонтальный (pad) и вертикальный (vpad)
// отступ в ячейке, кэш шрифтов (fs), текущая группа, позиция каретки.
struct Tb { dc: isize, px: i32, pad: i32, vpad: i32, fs: Vec<(u16, isize)>, grp: Option<Grp>, lo: usize, hi: usize, caret: Option<[i32; 4]> } // lo - каретка: её ячейка раскладывается по исходному тексту
// tb_new: создать Tb. ЧТО МОЖНО МЕНЯТЬ: pad = 8.0 - боковой отступ текста
// в ячейке (пиксели при 100% масштаба); vpad зависит от TV_PAD.
fn tb_new(h: isize, lo: usize) -> Tb {
    let dpi = unsafe { GetDpiForWindow(h) }.max(96) as f32;
    Tb { dc: unsafe { GetDC(h) }, px: (base_pt() * dpi / 72.0).round() as i32, pad: (8.0 * dpi / 96.0) as i32, vpad: (TV_PAD * dpi / 72.0) as i32, fs: vec![], grp: None, lo, hi: lo, caret: None }
}
// tb_free: освободить холст и шрифты. Порядок важен: сначала ReleaseDC,
// потом удалять шрифты.
fn tb_free(h: isize, b: &Tb) { unsafe { ReleaseDC(h, b.dc); for f in &b.fs { DeleteObject(f.1); } } } // шрифты удаляем после ReleaseDC: пока выбраны в DC, удалить нельзя
// avail: ширина области для таблиц и картинок = ширина окна минус левое поле
// (14) и запас справа (12), не меньше 200. ЧТО МОЖНО МЕНЯТЬ: 14 и 12.
fn avail(h: isize) -> i32 { let mut rc = [0i32; 4]; unsafe { GetClientRect(h, &mut rc); } (rc[2] - 14 - 12).max(200) } // 14 - левое поле, 12 - запас справа
// tfont: получить (или создать и запомнить) шрифт для набора флагов оформления
// (жирный 1, курсив 2, код 4, зачёркнутый 16, индекс 32/64 - мельче,
// подчёркнутый 8/128). Размер = base в пикселях; индексы - 70% размера.
fn tfont(b: &mut Tb, fl: u16) -> isize {
    if let Some(f) = b.fs.iter().find(|f| f.0 == fl) { return f.1; }
    let f = unsafe { CreateFontW(-(if fl & 96 != 0 { b.px * 7 / 10 } else { b.px }), 0, 0, 0, if fl & 1 != 0 { 700 } else { 400 }, ((fl >> 1) & 1) as u32, (((fl >> 3) | (fl >> 7)) & 1) as u32, ((fl >> 4) & 1) as u32, 1, 0, 0, 5, 0, w(if fl & 4 != 0 { CODE } else { UI }).as_ptr()) };
    b.fs.push((fl, f)); f
}
// tsize: измерить ширину и высоту текста s в данном шрифте (GetTextExtentPoint32W).
fn tsize(b: &mut Tb, fl: u16, s: &[u16]) -> [i32; 2] {
    let mut z = [0i32; 2];
    let f = tfont(b, fl);
    let _g = SelectObj::new(b.dc, f);
    unsafe { GetTextExtentPoint32W(b.dc, s.as_ptr(), s.len() as i32, &mut z); }
    z
}
// table_group: найти все подряд идущие строки таблицы вокруг абзаца ps:
// идём вниз, пока строки похожи на таблицу, затем вверх.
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
// br_split: разделить ячейку по тегам <br>, <br/>, <br /> (явный перенос
// строки внутри ячейки; Shift+Enter вставляет такой тег). Возвращает
// (начало строки, конец строки, конец тега). Код 60 "<", 98 "b", 114 "r", 62 ">".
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
// cell_lines: ячейка -> список строк, каждая строка -> список "прогонов" (runs).
fn cell_lines(c: &[u16], hdr: bool) -> Vec<Vec<Run>> { br_split(c).into_iter().map(|(a, b, _)| runs(&c[a..b], hdr)).collect() }
// act_cell: номер активной ячейки (где каретка) в строке [a, e); None,
// если каретка не в этой строке или идёт выделение рамкой по ячейкам.
// Номер ячейки под кареткой lo в строке таблицы [a,e): число "|" левее каретки минус первый.
fn act_cell(t: &[u16], a: usize, e: usize, lo: usize) -> Option<usize> {
    (!DSEL.load(Relaxed) && (a..=e).contains(&lo)).then(|| cell_of(t, a, e, lo))
}
// cell_of: номер ячейки для позиции p = число "|" левее минус первая черта.
// Номер ячейки строки [a,e) для позиции p: число "|" левее неё минус первый; правее последнего "|" - последняя ячейка.
fn cell_of(t: &[u16], a: usize, e: usize, p: usize) -> usize {
    let pipes = |r: &[u16]| r.iter().filter(|&&c| c == 124).count();
    pipes(&t[a..p]).saturating_sub(1).min(pipes(&t[a..e]).saturating_sub(2))
}
// sel_block: выделение нескольких ячеек таблицы - это ПРЯМОУГОЛЬНИК ячеек
// (как в Word), а не сплошной текст. Возвращает (строка от, до, столбец
// от, до) или None, если выделено в пределах одной ячейки.
// Выделение, накрывающее несколько ячеек одной таблицы, - прямоугольник ячеек (как в Word), а не подряд идущий текст: иначе при протяжке в третьем столбце закрашивался и первый.
// Возвращает (строки от, до, столбцы от, до). Конец выделения в начале строки (тройной клик) относим к концу предыдущей.
fn sel_block(t: &[u16], rows: &[(usize, usize, bool)], lo: usize, hi: usize) -> Option<(usize, usize, usize, usize)> {
    if lo >= hi { return None; }
    let hi = if rows.iter().any(|r| r.0 == hi) { hi - 1 } else { hi };
    let f = |p: usize| { let j = rows.iter().position(|r| (r.0..=r.1).contains(&p))?; Some((j, if rows[j].2 { 0 } else { cell_of(t, rows[j].0, rows[j].1, p) })) };
    let ((r1, c1), (r2, c2)) = (f(lo)?, f(hi)?);
    ((r1, c1) != (r2, c2)).then(|| (r1.min(r2), r1.max(r2), c1.min(c2), c1.max(c2)))
}
// raw_range: исходный (необработанный) диапазон ячейки под кареткой с
// запасом, чтобы каретка у "|" тоже считалась внутри.
// Исходный диапазон ячейки c (срез t) под кареткой lo: обрезанный по пробелам текст, расширенный до каретки (она может стоять среди пробелов у "|").
fn raw_range(t: &[u16], c: &[u16], lo: usize) -> (usize, usize) {
    let s = (c.as_ptr() as usize - t.as_ptr() as usize) / 2;
    let e = s + c.len();
    let l = lo.clamp(t[..s].iter().rposition(|&x| x == 124).map_or(0, |i| i + 1), (e..t.len()).find(|&i| t[i] == 124).unwrap_or(t.len()));
    (s.min(l), e.max(l))
}
// raw_lines: строки активной ячейки показываются ИСХОДНЫМ текстом (как
// строка с кареткой в обычном тексте), но "<br>" только переносит строку и
// не видно. Возвращает (смещение начала экранной строки в тексте ячейки, текст).
// Активная ячейка показывает исходный текст (как строка с кареткой в обычном тексте), но "<br>" не виден: он только переносит строку.
// Возвращает (смещение начала строки экрана в тексте ячейки, её текст).
fn raw_lines(b: &mut Tb, c: &[u16], hdr: bool, inner: i32) -> Vec<(usize, Vec<u16>)> {
    let mut out = vec![];
    for (s, e, _) in br_split(c) {
        let mut off = s;
        for ln in wrap(b, &[(c[s..e].to_vec(), hdr as u16, None)], inner) {
            let txt: Vec<u16> = ln.into_iter().flat_map(|r| r.0).collect();
            let n = txt.len();
            // (конец функции raw_lines: возвращаем список экранных строк ячейки)
            out.push((off, txt));
            off += n;
        }
    }
    out
}
// ===== wrap: перенос текста ячейки по словам =====
// Берёт куски текста (прогоны) и укладывает в строки шириной не больше
// inner пикселей: слово вместе с пробелом после него; слишком длинное слово
// режется по символам. Возвращает список строк.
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
// ===== fit: подгонка ширин столбцов =====
// Если сумма ширин больше доступной (avail), широкие столбцы сжимаются
// пропорционально, а узкие остаются как есть.
// Ширины столбцов: естественные, а если не влезают в avail - широкие сжимаются пропорционально, узкие остаются.
fn fit(ws: &mut [i32], avail: i32) {
    if ws.is_empty() || ws.iter().sum::<i32>() <= avail { return; }
    let share = avail / ws.len() as i32;
    let (big, small) = (ws.iter().filter(|&&x| x > share).sum::<i32>(), ws.iter().filter(|&&x| x <= share).sum::<i32>());
    for x in ws.iter_mut().filter(|x| **x > share) { *x = ((*x as i64 * (avail - small).max(avail / 2) as i64 / big as i64) as i32).max(share / 2); }
}
// ===== table_fit: РАСЧЁТ РАСКЛАДКИ ТАБЛИЦЫ =====
// Считает ширины столбцов (по самому длинному содержимому + отступы по
// краям) и число текстовых строк в каждой строке таблицы. Результат
// складывается в b.grp. Вызывается и при оформлении (для высоты), и при
// рисовании - значения совпадают.
// Расчёт дорогой (измеряет текст), поэтому последние 24 раскладки
// запоминаются в TFIT, ключ - хеш текста таблицы, ширины, размера шрифта и
// положения каретки. ЧТО МОЖНО МЕНЯТЬ: число 24 - сколько таблиц помнить.
// Раскладка группы с абзацем ps (кэш в b.grp): ширины столбцов и число строк текста у каждой строки таблицы.
// TFIT: кэш раскладок таблиц (ключ, раскладка).
static TFIT: Mutex<Vec<(u64, Grp)>> = Mutex::new(Vec::new());
fn table_fit(b: &mut Tb, t: &[u16], ps: usize, av: i32) {
    // Если раскладка этой группы уже есть - ничего не считаем.
    if b.grp.as_ref().is_some_and(|g| g.0.iter().any(|r| r.0 == ps)) { return; }
    let rows = table_group(t, ps);
    // Пояснение автора: раньше раскладка пересчитывалась на каждый WM_PAINT и
    // вызывала дёрганье - теперь кэш.
    // Раскладка (замеры текста GDI по каждому прогону каждой ячейки) считалась заново при каждом WM_PAINT, в том числе на каждой полоске при прокрутке: отсюда дёрганье, когда в кадр входит таблица.
    // Результат зависит только от текста группы, ширины, размера шрифта и ячейки с кареткой, поэтому помним последние раскладки (память - несколько чисел на таблицу).
    let (first, last) = (rows[0].0, rows[rows.len() - 1].1);
    // tkey - ключ кэша: хеш из текста таблицы, ширины, размера шрифта и ячейки с кареткой.
    let tkey = t[first..last.min(t.len())].iter().fold(first as u64 ^ (av as u64) << 20 ^ (b.px as u64) << 40 ^ DSEL.load(Relaxed) as u64, |h, &c| (h ^ c as u64).wrapping_mul(0x100_0000_01B3)) ^ if (first..=last).contains(&b.lo) { (b.lo as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) } else { 0 };
    if let Some(g) = TFIT.lock().unwrap().iter().find(|g| g.0 == tkey) { b.grp = Some(g.1.clone()); return; }
    // Разбор всех строк таблицы на ячейки, строки ячейки и прогоны (parsed).
    let parsed: Vec<Vec<Vec<Vec<Run>>>> = rows.iter().enumerate().map(|(k, &(a, e, sep))| if sep { vec![] } else { let h = rows.get(k + 1).is_some_and(|r| r.2); cells(t, a, e).unwrap().iter().map(|c| cell_lines(c, h)).collect() }).collect();
    // --- шаг: естественная ширина столбцов ---
    // Для каждой ячейки измеряем самую длинную строку и прибавляем боковые
    // отступы (2 * pad); ширина столбца = максимум по всем строкам.
    let mut ws: Vec<i32> = vec![];
    for r in &parsed {
        for (i, c) in r.iter().enumerate() {
            let mut wd = 0;
            for l in c { let lw = l.iter().map(|x| tsize(b, x.1, &x.0)[0]).sum::<i32>(); wd = wd.max(lw); }
            wd += 2 * b.pad;
            if i < ws.len() { ws[i] = ws[i].max(wd); } else { ws.push(wd); }
        }
    }
    // Подгоняем под доступную ширину окна.
    fit(&mut ws, av);
    // --- шаг: сколько строк текста в каждой строке таблицы ---
    // Берём максимум по ячейкам (активная ячейка считается по исходному тексту).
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
    // Сохраняем результат и кладём в кэш (если кэш полный - самая старая
    // раскладка удаляется).
    b.grp = Some((rows, ws, nl));
    let mut c = TFIT.lock().unwrap();
    if c.len() >= 24 { c.remove(0); } // самые старые раскладки уходят
    c.push((tkey, b.grp.clone().unwrap()));
}
// run_x: смещение по горизонтали (в пикселях) символа p внутри строки из
// прогонов - нужно, чтобы нарисовать подсветку найденного/выделенного.
// X-смещение символа p внутри строки из прогонов (для подсветки)
fn run_x(b: &mut Tb, ln: &[Run], mut p: usize) -> i32 {
    let mut x = 0;
    for (txt, fl, _) in ln { if p <= txt.len() { return x + tsize(b, *fl, &txt[..p])[0]; } x += tsize(b, *fl, txt)[0]; p -= txt.len(); }
    x
}
// ===== row_draw: НАРИСОВАТЬ ОДНУ СТРОКУ ТАБЛИЦЫ =====
// Параметры: b - рабочее место, m - холст (память), t - весь текст, ps -
// начало строки, x, y - где рисовать, rh - высота строки.
// Порядок: 1) заливка фона строки, 2) верхняя и нижняя линии, вертикальные
// линии столбцов, 3) текст каждой ячейки кусками с нужным шрифтом/цветом,
// 4) подсветка выделения, 5) своя мигающая каретка.
// ЧТО МОЖНО МЕНЯТЬ: цвет линий - th(4) (приглушённый цвет темы); фон шапки и
// разделителя - th(2) (цвет фона кода), фон обычной строки - th(0);
// цвет выделения ячеек - mix(th(0), th(5), 45) (45 - процент подмешивания
// цвета ссылок); цвет ==маркера== в ячейке - 0x3BEBFF (жёлтый, BBGGRR).
fn row_draw(b: &mut Tb, m: isize, t: &[u16], ps: usize, x: i32, y: i32, rh: i32) {
    let (rows, ws, _) = b.grp.clone().unwrap();
    let k = rows.iter().position(|r| r.0 == ps).unwrap();
    let (a, e, sep) = rows[k];
    let hdr = !sep && rows.get(k + 1).is_some_and(|r| r.2);
    let total: i32 = ws.iter().sum();
    // line - цвет линий сетки.
    let line = th(4);
    // Фон строки (перерисовка поверх, чтобы текст не накапливал "жирность").
    rect(m, x, y, total, rh, if hdr || sep { th(2) } else { th(0) }); // заливка стирает прошлую отрисовку: текст поверх себя же даёт жирнее (полутона сглаживания копятся). Шапка включает тонкий разделитель: не рвётся
    if hdr || k == 0 { rect(m, x, y, total, 1, line); } // верх: у шапки и у первой строки таблицы без шапки
    if !hdr { rect(m, x, y + rh - 1, total, 1, line); } // низ шапки - нижняя линия разделителя
    let mut cx = x;
    for wd in &ws { rect(m, cx, y, 1, rh, line); cx += wd; }
    rect(m, cx - 1, y, 1, rh, line);
    if sep { return; }
    // fh - высота строки текста; ai - номер активной ячейки; blk - блок
    // выделенных ячеек (если выделено несколько).
    let (fh, ai, blk) = (tsize(b, 0, &[65, 103])[1], act_cell(t, a, e, b.lo), sel_block(t, &rows, b.lo, b.hi));
    // Прозрачный фон текста (TRANSPARENT), чтобы заливка ячейки не затиралась.
    unsafe { SetBkMode(m, 1); } // TRANSPARENT
    cx = x;
    // Цикл по ячейкам строки: для каждой собираем экранные строки (активная -
    // исходным текстом и с кареткой, остальные - после оформления), рисуем
    // подсветку (если выделена), потом текст.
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
        // sc - цвет выделения ячейки; mix(a, b, 45) смешивает два цвета, берёт 45%
        // второго.
        let sc = mix(th(0), th(5), 45);
        if whole { rect(m, cx + 1, y + 1, ws[i] - 1, rh - 2, sc); }
        for (li, x1, x2) in hl { rect(m, cx + b.pad + x1, y + b.vpad + li as i32 * fh, x2 - x1, fh, sc); }
        // Рисуем текст каждой экранной строки куска за куском: фон маркера (если
        // ==выделение==), цвет текста по флагам (код - th(3), ссылка - th(5),
        // обычный - th(1)), TextOutW выводит строку.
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
    // Своя каретка: тонкий прямоугольник цвета текста, мигает по флагу BLINK.
    if let Some(c) = b.caret.filter(|c| c[1] >= y && c[3] <= y + rh && BLINK.load(Relaxed)) { rect(m, c[0], c[1], c[2] - c[0], c[3] - c[1], th(1)); } // своя каретка в той же буферной картинке
}
// ===== tick: рисование галки в квадрате чекбокса =====
// Галка составлена из тонких вертикальных прямоугольников - так проще и
// чётче, чем глифом шрифта.
// Галка в квадрате со стороной side и левым верхним углом (bx, by).
fn tick(dc: isize, bx: i32, by: i32, side: i32, c: u32) {
    let u = (side / 6).max(1);
    for k in 0..(2 * u) { rect(dc, bx + u + k, by + side / 2 + k, 1, u + 1, c); }
    for k in 0..(4 * u) { rect(dc, bx + 3 * u + k, by + side / 2 + 2 * u - k, 1, u + 1, c); }
}
// ===== copy_rect: прямоугольник кнопки "копировать" у блока кода =====
// Квадрат в правом верхнем углу блока. ЧТО МОЖНО МЕНЯТЬ: размер кнопки -
// clamp(12, 30): от 12 до 30 пикселей; отступ от правого края - 14.
// Кнопка копирования в правом верхнем углу блока кода: квадрат от высоты первой строки (rest: она выше обычной, см. hdr_line); тот же расчёт в hit_at.
fn copy_rect(wd: i32, y: i32, lh: i32) -> [i32; 4] { let s = (lh - 6).clamp(12, 30); let (x, t) = (wd - 14 - s, y + (lh - s) / 2); [x, t, x + s, t + s] }
// ===== copy_btn: значок кнопки копирования =====
// Рисуется прямоугольниками: два "листа" (задний и передний со сдвигом),
// после копирования - зелёная галка (цвета 0x48BB58 тёмная тема, 0x389848
// светлая; формат BBGGRR - ЧТО МОЖНО МЕНЯТЬ). Через 1.2 секунды (таймер 6)
// возвращается значок листов.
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
// ===== copy_at: область экрана, занимаемая кнопкой блока =====
// Нужна, чтобы перерисовывать только кнопку, а не весь экран.
// Область кнопки блока с началом ps: перерисовывается только она (полная инвалидация дёргала бы весь экран).
fn copy_at(ps: usize) -> [i32; 4] {
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    // (конец copy_at: берём верх блока и вычисляем прямоугольник кнопки)
    let y = pos(ps).1;
    copy_rect(rc[2], y, line_rect(ps)[3] - y)
}
// ===== bullet: рисование маркера списка =====
// Для пунктов "*" и "+" программа сама рисует значок по глубине вложенности:
// уровень 0 - закрашенный круг, 1 - кружок-контур, 2 - квадрат (как в
// браузерах). cx, cy - центр, d - диаметр в пикселях, c - цвет.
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
// ===== СВОРАЧИВАНИЕ РАЗДЕЛОВ (folding) =====
// FOLD - список заголовков, раздел которых свёрнут (запоминаются позиции
// начала строк; они сдвигаются вместе с правками). Раздел - всё от строки
// после заголовка до следующего заголовка того же или более высокого уровня.
// Свёрнутое прячется атрибутом "скрытый" (T_HIDE). Файл при этом не
// меняется, а состояние свёрнутости при закрытии не сохраняется.
// Сворачивание разделов: FOLD - начала абзацев-заголовков (сдвигаются вместе с правками). Раздел - от следующей строки до заголовка того же или более высокого уровня;
// скрывается тем же атрибутом, что и маркеры (скрытый абзац вместе со знаком конца схлопывается; на Windows не проверено). Файл не меняется. Заголовки внутри ``` не различаются.
// QUIET: true, пока дерево файлов перестраивается - смена выбора в этот
// момент не должна открывать файлы.
static QUIET: AtomicBool = AtomicBool::new(false); // дерево перестраивается: смена выбора не открывает файлы
static FOLD: Mutex<Vec<usize>> = Mutex::new(Vec::new());
// head_level: уровень заголовка в строке ps (число # в начале, 1..6;
// 0 - не заголовок; после # обязателен пробел).
fn head_level(t: &[u16], ps: usize) -> usize { let h = t[ps.min(t.len())..].iter().take_while(|&&c| c == 35).count(); if (1..=6).contains(&h) && t.get(ps + h) == Some(&32) { h } else { 0 } }
// fold_range: диапазон текста, который скрывается при сворачивании
// заголовка ps: от следующей строки до заголовка того же/более высокого уровня.
fn fold_range(t: &[u16], ps: usize) -> Option<(usize, usize)> {
    let lv = head_level(t, ps);
    let a = eol(t, ps) + 1;
    if lv == 0 || a >= t.len() { return None; }
    let mut s = a;
    while s < t.len() { let h = head_level(t, s); if h > 0 && h <= lv { break; } s = eol(t, s) + 1; }
    Some((a, s.min(t.len())))
}
// fold_ranges: список всех свёрнутых диапазонов. vis_at: "видимое" начало
// строки, если позиция попала в свёрнутый кусок (RichEdit считает такую
// строку началом скрытого текста, поэтому берём конец свёртки).
// Свёрнутые диапазоны и "видимое" начало строки: строка после свёрнутого раздела начинается для RichEdit в скрытом тексте, поэтому ps был бы абзацем из раздела
// (значок свёртки не рисовался, а заливка бралась от скрытой строки кода). Вложенные свёртки: берётся самый дальний конец.
fn fold_ranges(t: &[u16]) -> Vec<(usize, usize)> { FOLD.try_lock().map(|f| f.iter().filter_map(|&o| fold_range(t, o)).collect()).unwrap_or_default() }
fn vis_at(fr: &[(usize, usize)], t: &[u16], ci: usize) -> usize { fr.iter().filter(|r| (r.0..r.1).contains(&ci)).map(|r| r.1).max().map_or(ci, |e| e.min(t.len().saturating_sub(1))) }
// toggle_fold: свернуть/развернуть заголовок ps и перекрасить всё (restyle(true)).
fn toggle_fold(ps: usize) { { let mut f = FOLD.lock().unwrap(); if let Some(i) = f.iter().position(|&o| o == ps) { f.remove(i); } else { f.push(ps); } } restyle(true); }
// m_at: позиция первого непробельного символа (после отступа из пробелов).
fn m_at(t: &[u16], a: usize) -> usize { a + t[a..].iter().take_while(|&&c| c == 32).count() } // позиция маркера после пробелов отступа
// task_at: если строка - чекбокс "- [ ] ", "- [x] " (в том числе вложенный
// с отступом), вернуть позицию "-"; иначе None. Используется при оформлении,
// рисовании и клике.
// Задача "- [ ] ", в том числе вложенная (отступ из пробелов): позиция "-" или None. Общий разбор для стилизации, рисования и клика.
fn task_at(t: &[u16], a: usize, e: usize) -> Option<usize> { let m = m_at(t, a); (e >= m + 6 && t[m..m + 3] == [45, 32, 91] && t[m + 4..m + 6] == [93, 32] && matches!(t[m + 3], 32 | 120 | 88)).then_some(m) }
// ===== tint: полупрозрачная заливка =====
// Закрашивает прямоугольник r цветом c с прозрачностью a (0..255) поверх уже
// нарисованного: текст остаётся виден, меняется только фон. Используется для
// фона цитат, плашек callout и блоков кода.
// ЧТО МОЖНО МЕНЯТЬ: прозрачность задаётся в decorate (числа 46, 34, 48, 40
// рядом с fill): больше число - плотнее заливка.
// Полупрозрачная заливка прямоугольника поверх уже нарисованного текста (AlphaBlend с точкой 1x1): текст остаётся видимым, фон окрашивается.
// m - общий DC с точкой 1x1 (создаётся один раз на проход decorate: создание DC и битмапа на каждую строку замедляло перерисовку).
fn tint(dc: isize, m: isize, r: [i32; 4], c: u32, a: u32) {
    if r[2] <= r[0] || r[3] <= r[1] { return; }
    rect(m, 0, 0, 1, 1, c);
    unsafe { AlphaBlend(dc, r[0], r[1], r[2] - r[0], r[3] - r[1], m, 0, 0, 1, 1, a << 16); } // BLENDFUNCTION: SourceConstantAlpha в третьем байте
}
// ===== decorate: ГЛАВНАЯ ФУНКЦИЯ РИСОВАНИЯ ПОВЕРХ ТЕКСТА =====
// Вызывается после того, как RichEdit сам отрисовал свою область (WM_PAINT).
// Здесь рисуются: заливка цитат/callout/блоков кода, значки сворачивания
// (треугольники), картинки, таблицы (сетка и текст ячеек), горизонтальные
// линии, полоска цитаты слева, квадратики чекбоксов, маркеры списков,
// кнопка "копировать" у блока кода, своя каретка в таблице.
// Параметры: h - окно, up - область, которую только что перерисовал
// RichEdit (рисуем только её), rg - область обрезки.
// Схема: 1) копируем кусок экрана в картинку в памяти (двойная буферизация,
// чтобы не было мерцания), 2) идём по видимым строкам сверху вниз и
// дорисовываем нужное, 3) одним копированием возвращаем результат на экран.
fn decorate(h: isize, up: [i32; 4], rg: isize) { // up - область, которую только что перерисовал RichEdit: вне неё экран не трогаем
    // Берём общие данные (снимок текста и блоки кода). Если сейчас идёт
    // стилизация и замок занят - ничего не рисуем (try_lock не ждёт).
    let (Ok(prev), Ok(fences)) = (PREV.try_lock(), FENCES.try_lock()) else { return }; // идёт перестилизация: рисовать нечего
    let (t, lo, hi) = (&prev.0, prev.1, prev.2);
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(h, &mut rc); }
    // Ограничиваем область рисования размером окна; пустая область - выходим.
    let up = [up[0].max(0), up[1].max(0), up[2].min(rc[2]), up[3].min(rc[3])]; // буфер - только область обновления: мигание каретки и полоска прокрутки не копируют всё окно
    if up[2] <= up[0] || up[3] <= up[1] { return; }
    // dl/dh - выделение для расчёта ячеек таблицы (особый режим выделения
    // DSEL - рамкой по ячейкам).
    let (dl, dh) = if DSEL.load(Relaxed) { (DLO.load(Relaxed), DHI.load(Relaxed)) } else { (lo, hi) };
    let mut tb = tb_new(h, dl);
    tb.hi = dh; // выделение: ячейки таблицы красят его сами (текст строки скрыт)
    // sdc - холст окна, av - доступная ширина.
    let (sdc, av) = (tb.dc, avail(h)); // оконный DC из tb_new - и источник, и приёмник
    // Двойная буферизация: копия экрана + наши фигуры собираются в памяти и уходят одним BitBlt: нет кадров "стёрли - дорисовали" (чекбоксы, таблицы).
    // Создаём два холста в памяти: dc - на нём собираем кадр, tm - для
    // полупрозрачных заливок и картинок (с точкой 1x1).
    let (dc, tm, mem_bm, tbm) = unsafe { (CreateCompatibleDC(sdc), CreateCompatibleDC(sdc), CreateCompatibleBitmap(sdc, up[2] - up[0], up[3] - up[1]), CreateCompatibleBitmap(sdc, 1, 1)) };
    let (old_bm, old_tbm) = unsafe { (SelectObject(dc, mem_bm), SelectObject(tm, tbm)) };
    // Копируем текущее содержимое экрана в наш холст (BitBlt) и настраиваем
    // систему координат и область обрезки.
    unsafe { SetViewportOrgEx(dc, -up[0], -up[1], null_mut()); BitBlt(dc, up[0], up[1], up[2] - up[0], up[3] - up[1], sdc, up[0], up[1], 0x00CC_0020); OffsetRgn(rg, -up[0], -up[1]); SelectClipRgn(dc, rg); } // рисуем в координатах клиента: начало буфера сдвинуто, регион клипа - в координатах устройства // клип по точной области обновления: между разрозненными областями заливка не копится
    tb.dc = dc;
    // Прокрутка двигает уже нарисованные пиксели вместе с оверлеем; прямоугольник своей каретки сдвигаем так же.
    // Прокрутка: если текст прокрутился, сдвигаем прямоугольник своей каретки
    // вместе с ним.
    let mut sp = [0i32; 2];
    send(EM_GETSCROLLPOS, 0, sp.as_mut_ptr() as isize);
    let dy = sp[1] - SCR.swap(sp[1], Relaxed);
    let old = { let mut c = CARET.lock().unwrap(); if dy != 0 && c[2] > c[0] { c[1] -= dy; c[3] -= dy; } *c };
    // line - номер экранной строки, с которой начинаем (на строку выше первой
    // видимой: там может быть ссылка на картинку, а сама картинка под ней видна).
    let mut line = (send(EM_GETFIRSTVISIBLELINE, 0, 0).max(0) as usize).saturating_sub(1); // на строку выше: строка ссылки может уйти за верх, а картинка под ней ещё видна
    let mut last = usize::MAX;
    let fr = fold_ranges(t);
    let mut btns = vec![];
    // --- ЦИКЛ ПО ВИДИМЫМ СТРОКАМ ---
    // Для каждой строки узнаём: позицию на экране (x, y), абзац (ps..pe), есть ли
    // здесь каретка (here), картинка (im), высоту строки (lh). Пропускаем строки,
    // скрытые свёрткой (lh0 <= 0), выше области и выходим, когда ушли ниже.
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
        let lh0 = if nx > 0 { pos(nx as usize).1 - y } else if let Some(i) = &im { img_lh(h, here, i.1) } else { 20 };
        if lh0 <= 0 { line += 1; continue; } // строка скрыта (свёрнутый раздел)
        let lh = lh0.max(8);
        if y >= up[3].min(rc[3]) { break; }
        if y + lh <= up[1] { line += 1; continue; }
        // code - находится ли строка внутри блока кода.
        let k = fences.partition_point(|f| f.0 <= ps);
        let code = k > 0 && fences[k - 1].1 >= ps; // внутри блока кода
        let row = if ci == ps && !code { cells(t, ps, pe) } else { None };
        // --- шаг: полупрозрачный фон строки ---
        // fill = (цвет, прозрачность). Блок кода - th(4) с прозрачностью 46;
        // callout - цвет вида (из KINDS) с 48/40 (тёмная/светлая тема); обычная цитата -
        // th(3) с 34. ЧТО МОЖНО МЕНЯТЬ: эти числа и цвета.
        // Заливка на всю строку, в том числе под кареткой, только внутри перерисованной области (иначе слои складываются): выноска - цветом вида, цитата - цветом полосы, блок кода - нейтральная
        let fill = if code { Some((th(4), 46)) } else if row.is_none() && t[ps..pe].starts_with(&[62, 32]) { Some(callout(t, ps).map_or((th(3), 34), |c| (co_color(c.0), if DARK.load(Relaxed) { 48 } else { 40 }))) } else { None };
        // --- шаг: значок свёртки (треугольник) слева от заголовка ---
        // Вниз - раздел раскрыт; вправо - свёрнут. Рисуется короткими отрезками.
        if ci == ps && !code && head_level(t, ps) > 0 { // значок сворачивания слева от заголовка: ▼ раскрыт, ▶ свёрнут
            let (cx, cy) = (x - 9, y + lh * 55 / 100);
            if FOLD.try_lock().is_ok_and(|f| f.contains(&ps)) { for k in 0..5 { rect(dc, cx - 2 + k, cy - 4 + k, 1, 9 - 2 * k, th(4)); } } else { for k in 0..5 { rect(dc, cx - 4 + k, cy - 2 + k, 9 - 2 * k, 1, th(4)); } }
        }
        // Накладываем заливку на строку.
        if let Some((col, a)) = fill { tint(dc, tm, [(x - 9).max(up[0]), y.max(up[1]), (rc[2] - 8).min(up[2]), (y + lh).min(up[3])], col, a); }
        // Запоминаем кнопку "копировать" первой строки блока кода - нарисуем её
        // после цикла, чтобы заливка следующей строки не закрыла её.
        if code && ci == ps && fences[k - 1].0 == ps { btns.push((copy_rect(rc[2], y, lh), COPIED.load(Relaxed) == ps)); } // кнопка копирования рисуется после цикла: заливка следующей строки не ложится на неё
        // --- шаг: картинка --- копируем её с прозрачностью под строкой ссылки.
        if ci == ps && !code && row.is_none() && let Some((iw, ih, bm)) = im {
            let iy = y + (lh - ih - 3).max(0);
            unsafe { SelectObject(tm, bm); AlphaBlend(dc, x, iy, iw, ih, tm, 0, 0, iw, ih, 0x01FF_0000); SelectObject(tm, tbm); } // AC_SRC_ALPHA, прозрачность 255
        }
        // --- шаг: таблица --- считаем раскладку (table_fit) и рисуем строку (row_draw).
        if let Some(c) = row { // строки таблицы рисуются и при каретке в них (правка на месте); исключение - сырой разделитель
            if !(here && is_sep(&c)) { table_fit(&mut tb, t, ps, av); row_draw(&mut tb, dc, t, ps, x, y, if pe + 1 < t.len() { pos(pe + 1).1 - y } else { lh }); }
        // Иначе, если каретки здесь нет и это не код, рисуем элементы разметки:
        // горизонтальную линию (---), полосу слева у цитаты (3 px, цвет вида),
        // квадратик чекбокса (пустой - рамка, выполненный - зелёный с белой галкой;
        // ЧТО МОЖНО МЕНЯТЬ: зелёный 0x48BB58 / 0x389848, размер side от 12 до 16 px)
        // или фигурный маркер списка.
        } else if !here && !code {
            if ci == ps && is_rule(&t[ps..pe]) { rect(dc, x, y + lh / 2, rc[2] - x - 8, 1, th(4)); }
            else if t[ps..pe].starts_with(&[62, 32]) { rect(dc, x - 9, y, 3, lh, callout(t, ps).map_or(th(3), |c| co_color(c.0))); }
            else if ci == ps && let Some(mk) = task_at(t, ps, pe) {
                let ((x1, _), (x2, _)) = (pos(mk + 2), pos(mk + 5));
                let side = (x2 - x1).min(lh - 6).clamp(12, 16);
                let (bx, by) = (x1 + (x2 - x1 - side) / 2, y + (lh - side) / 2);
                rect(dc, x1, y, x2 - x1, lh, th(0));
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
                rect(dc, x1, y, x2 - x1, lh, th(0));
                bullet(dc, (mk - ps).div_ceil(4) % 3, (x1 + x2) / 2, y + lh * 56 / 100, (tb.px * 3 / 10).max(4), th(1));
            }
        }
        // Переходим к следующей экранной строке.
        line += 1;
    }
    // Рисуем кнопки "копировать" блоков кода, запоминаем прямоугольник своей каретки.
    for (r, done) in btns { copy_btn(dc, r, done); }
    if let Some(c) = tb.caret { *CARET.lock().unwrap() = c; } else if old[3] > up[1] && old[1] < up[3] { *CARET.lock().unwrap() = [0; 4]; } // строка с кареткой перерисована и каретки в ней уже нет
    // --- финал: выводим готовый кадр на экран одним копированием и освобождаем
    // все созданные холсты и кисти (чтобы не было утечки ресурсов Windows) ---
    unsafe {
        BitBlt(sdc, up[0], up[1], up[2] - up[0], up[3] - up[1], dc, up[0], up[1], 0x00CC_0020);
        SelectObject(tm, old_tbm); DeleteObject(tbm); DeleteDC(tm);
        SelectObject(dc, old_bm); DeleteObject(mem_bm); DeleteDC(dc);
    }
    tb.dc = sdc;
    tb_free(h, &tb);
}
// ===== БУФЕР ОБМЕНА =====
// Копирование/вырезание кладёт в буфер текст выделения как есть (в нём уже
// Markdown: **, |, ```), без RTF - иначе в Word и мессенджеры уехали бы
// скрытые символы, шрифт 1 пт и наши цвета. Вставка берёт только текст.
// Служебные числа: формат CF_UNICODETEXT = 13; память для буфера выделяется
// GlobalAlloc с флагами 0x42, после SetClipboardData она принадлежит системе.
//
// clip_set(текст): положить текст в буфер обмена.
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
// clip_raw(формат): прочитать из буфера сырые байты нужного формата.
// clip_u16(формат): то же, но как текст UTF-16.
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
// (clip_u16 - см. описание выше)
fn clip_u16(fmt: u32) -> Option<String> { clip_raw(fmt).map(|b| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect::<Vec<_>>())) }
// clip_html: достать HTML из буфера (формат "HTML Format": UTF-8 с
// заголовком; нужный кусок лежит между метками StartFragment и EndFragment).
// Используется при вставке со страниц сайтов и из чатов.
// "HTML Format": UTF-8 с заголовком; нужный кусок между комментариями-маркерами (смещения из заголовка не нужны).
fn clip_html() -> Option<String> {
    let b = clip_raw(unsafe { RegisterClipboardFormatW(w("HTML Format").as_ptr()) })?;
    let t = String::from_utf8_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]).into_owned();
    t.get(t.find("<!--StartFragment-->")? + 20..t.find("<!--EndFragment-->")?).map(str::to_string)
}
// ===== copy_md: копировать выделенное как Markdown =====
// Берёт выделенный текст и кладёт в буфер обмена. Вызывается по Ctrl+C и
// Ctrl+X (после копирования вырезание удаляет выделение).
fn copy_md() {
    let s = sel();
    let (lo, hi, t) = (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize, get_editor_text());
    // (copy_md: если ничего не выделено - выходим; иначе кладём выделенный
    // кусок в буфер через clip_md.)
    if hi <= lo || lo >= t.len() { return; }
    clip_md(&t[lo..hi.min(t.len())]);
}
// clip_md: подготовить текст к буферу Windows (перевод строки там \\r\\n:
// каждый символ 13 дополняется символом 10) и положить в буфер.
fn clip_md(t: &[u16]) { // в буфере Windows перевод строки \r\n
    let mut md = Vec::with_capacity(t.len());
    for &c in t { if c == 13 { md.extend([13, 10]); } else { md.push(c); } }
    clip_set(&md);
}
// ===== insert: вставить текст в позицию каретки =====
// Заменяет выделение (или вставляет в позицию каретки) переданным Markdown.
// Значение 1 в EM_REPLACESEL - "можно отменить Ctrl+Z".
fn insert(md: &str) { send(EM_REPLACESEL, 1, w(&md.replace("\r\n", "\r").replace('\n', "\r")).as_ptr() as isize); } // 1 = можно отменить
// ===== paste: ВСТАВКА ИЗ БУФЕРА ОБМЕНА (Ctrl+V) =====
// Порядок проверки, что лежит в буфере:
//  1) файлы из Проводника - копируются во "вложенные файлы" рядом с
//     заметкой и вставляется ссылка (иначе RichEdit вставил бы картинку объектом);
//  2) адрес с заголовком от Firefox (формат text/x-moz-url) -> [заголовок](адрес);
//  3) HTML (страницы, чаты, Word, ссылки из Chrome/Edge) -> Markdown (html_to_md);
//  4) обычный текст;
//  5) только картинка - сохраняется файлом, вставляется ![[имя]].
// Если голый адрес - вставляется как есть. Возвращает true, если вставили.
// Вставка без сети: заголовок страницы берётся из самого буфера. Firefox кладёт "text/x-moz-url" (адрес, перевод строки, заголовок), Chrome/Edge при
// копировании ссылки - CF_HTML с <a href>. Иначе HTML -> Markdown, иначе обычный текст; голый адрес вставляется как есть.
fn paste() -> bool {
    // Шаг 1: файлы из Проводника.
    let fs = clip_files();
    if !fs.is_empty() { let a = attach(&fs); if !a.is_empty() { insert(&a); return true; } } // файлы из Проводника: копия во вложения и ссылка (иначе RichEdit вставил бы картинку объектом)
    // text - обычный текст из буфера (формат 13 = CF_UNICODETEXT).
    let text = clip_u16(13);
    // Шаг 2: ссылка Firefox (адрес, перевод строки, заголовок) -> [заголовок](адрес).
    // Квадратные скобки в заголовке заменяются пробелами, чтобы не ломать ссылку.
    let moz = clip_u16(unsafe { RegisterClipboardFormatW(w("text/x-moz-url").as_ptr()) }).and_then(|m| {
        let (u, t) = m.split_once('\n')?;
        let (u, t) = (u.trim(), t.trim().replace(['[', ']'], " "));
        (!t.is_empty() && t != u).then(|| format!("[{t}]({u})"))
    });
    // Шаг 3: HTML -> Markdown. Если результат вида [url](url) (подпись равна
    // адресу) - упрощаем до голого url.
    let html = || clip_html().and_then(|h| html_to_md(&h)).map(|m| match m.strip_prefix('[').and_then(|r| r.strip_suffix(')')).and_then(|r| r.split_once("](")) { Some((a, b)) if a == b => a.to_string(), _ => m }); // [url](url) -> url
    // Берём первый найденный вариант: moz, иначе html, иначе text; если нет ни
    // одного - пробуем картинку (paste_image) и вставляем ![[имя]].
    let Some(md) = moz.or_else(html).or(text) else { return paste_image().is_some_and(|n| { insert(&format!("![[{n}]]")); true }) }; // только картинка: сохраняем и вставляем ссылку
    insert(&md);
    true
}

// ===== HTML -> MARKDOWN (html_to_md и вспомогательное) =====
// Нужно, чтобы вставка со страниц, из чатов ИИ и Word превращалась в чистый
// Markdown. Это "событийный разбор": HTML режется на токены (текст,
// открывающий тег, закрывающий тег) и по ним собирается Markdown. Текст без
// смысловых тегов (простые div/span, подсветка кода) не конвертируется - тогда
// вставляется обычный текст, иначе схлопнулись бы отступы.
// Если после вставки из чата получается не то - искать нужно здесь:
//  is_lang - список названий языков (подписи над кодом);
//  entities - HTML-сущности (&amp;, &lt;, &nbsp; и т.д.);
//  tokens - разбор тегов; Md - сборщик Markdown (open/close - реакция на теги).
// HTML -> Markdown для вставки из браузера, чатов, Word. Событийный разбор без дерева. Текст без смысловых тегов (подсветка кода редакторов,
// простые div/span) не конвертируется: возвращается None и вставляется обычный текст, иначе схлопнулись бы отступы.
// Подписи языков над блоками кода в чатах и на сайтах (отдельной строкой "dockerfile", "json").
// is_lang: является ли слово названием языка программирования (bash, json,
// python...) - такие подписи над блоком кода переносятся в ```язык.
// ЧТО МОЖНО МЕНЯТЬ: добавьте своё слово в список (через пробел).
fn is_lang(s: &str) -> bool {
    "bash sh shell zsh powershell ps1 cmd bat python py javascript js typescript ts json yaml yml toml xml html css scss sql rust go c cpp c++ csharp c# java kotlin swift php ruby dockerfile docker ini markdown md text plaintext diff lua perl r makefile nginx graphql http console terminal vb jsx tsx".split(' ').any(|x| x == s)
}
// entities: заменяет HTML-сущности на символы: &amp; -> &, &lt; -> <,
// &nbsp; -> пробел, &mdash; -> тире, &#1234; и &#x1F4A9; - по номеру символа.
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
// Tok: токен HTML - текст, открывающий тег (имя + атрибуты) или закрывающий.
enum Tok { Text(String), Open(String, Vec<(String, String)>), Close(String) }
// tokens: разбивает HTML на токены. Пропускает комментарии <!-- -->;
// учитывает кавычки внутри тегов; заголовки, сделанные через
// role="heading" (Google, чаты), считает тегами h1..h6.
fn tokens(h: &str) -> Vec<Tok> {
    let (b, mut v, mut i) = (h.as_bytes(), vec![], 0);
    let mut st: Vec<(String, Option<String>)> = vec![]; // открытые теги: (имя, замена). <div role="heading" aria-level="2"> (Google, чаты) = <h2>
    while i < b.len() {
        if b[i] != b'<' { let e = h[i..].find('<').map_or(b.len(), |x| i + x); v.push(Tok::Text(entities(&h[i..e]))); i = e; continue; }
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
        if !(matches!(name.as_str(), "br" | "hr" | "img" | "input" | "meta" | "link" | "source" | "wbr") || inner.ends_with('/')) { st.push((name.clone(), heading.clone())); }
        v.push(Tok::Open(heading.unwrap_or(name), at));
    }
    v
}
// ===== Md: сборщик Markdown =====
// Поля: out - результат; bq - глубина цитаты; lists - стек списков; pre -
// внутри блока кода; cell - внутри ячейки таблицы; rows/row - собираемая
// таблица; links/opens/saved - служебные стеки для ссылок, пар маркеров,
// ячеек; math - разбор формул. (Derive Default - все поля начинаются
// пустыми.)
#[derive(Default)]
struct Md { out: String, bq: usize, lists: Vec<(bool, usize)>, pre: bool, cell: bool, blank: bool, lead: bool, semantic: bool, lang_at: usize, opens: Vec<usize>, links: Vec<Option<String>>, saved: Vec<String>, row: Vec<String>, rows: Vec<Vec<String>>, skip: Option<(String, usize)>, mark: usize, math: Option<(bool, String)>, ann: bool }
impl Md {
    // prefix: начало каждой строки: "> " для цитат и отступ 4 пробела на уровень
    // вложенного списка (в ячейках пусто).
    fn prefix(&self) -> String { if self.cell { String::new() } else { "> ".repeat(self.bq) + &"    ".repeat(self.lists.len().saturating_sub(1)) } }
    // push: добавить текст в результат; в начале строки сначала ставится prefix.
    // Ограждения ``` всегда с колонки 0 (редактор узнаёт их только там).
    fn push(&mut self, s: &str) {
        if s.is_empty() { return; }
        // Строка внутри пункта списка (второй абзац, текст после вложенного списка) сдвигается под текст пункта; ограждения ``` остаются в колонке 0.
        // Блок кода всегда с колонки 0 (редактор узнаёт ограждение в начале строки; вложенный список сдвигал его на 4 пробела): только "> " цитаты.
        if self.out.is_empty() || self.out.ends_with('\n') { let p = if self.pre || s.starts_with("```") { "> ".repeat(if self.cell { 0 } else { self.bq }) } else { self.prefix() + if !self.lists.is_empty() && !self.cell { "   " } else { "" } }; self.out.push_str(&p); }
        self.out.push_str(s);
        self.blank = false;
    }
    // Сразу после маркера пункта перенос не нужен: <li><p>текст</p></li> (Google, DeepSeek) иначе давал "1." отдельной строкой, а текст под ним.
    // nl: перейти на новую строку (если ещё не там). Сразу после маркера пункта
    // перенос не нужен (иначе "1." оказывалось бы отдельной строкой).
    // blank: пустая строка между блоками (один раз подряд).
    fn nl(&mut self) { if self.out.len() != self.mark && !self.out.is_empty() && !self.out.ends_with('\n') { self.out.push('\n'); } }
    // (blank - пустая строка между блоками; см. выше.)
    fn blank(&mut self) {
        self.nl();
        if !self.out.is_empty() && !self.blank && !self.cell { let p = self.prefix(); self.out.push_str(p.trim_end()); self.out.push('\n'); self.blank = true; }
    }
    // text: добавить текст: пробельные символы схлопываются в один пробел, в
    // блоке кода - как есть.
    fn text(&mut self, t: &str) {
        if self.pre { for l in t.split_inclusive('\n') { self.push(l); } return; }
        let core = t.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut s = if core.is_empty() { if t.is_empty() { String::new() } else { " ".into() } } else { format!("{}{core}{}", if t.starts_with(char::is_whitespace) { " " } else { "" }, if t.ends_with(char::is_whitespace) { " " } else { "" }) };
        if self.lead || self.out.is_empty() || self.out.ends_with([' ', '\n']) { s = s.trim_start().to_string(); }
        if !s.is_empty() { self.lead = false; self.push(&s); }
    }
    // begin/end: открывающий и закрывающий маркеры встраиваемого оформления
    // (**жирный** и т.п.). Закрывающий ставится перед хвостовыми пробелами
    // (иначе "**текст **" не работает), пустой элемент удаляется.
    // Открывающий маркер встраиваемого элемента; закрывающий ставится перед хвостовыми пробелами (иначе "**текст **" не работает), пустой элемент удаляется.
    fn begin(&mut self, m: &str) { self.push(m); self.opens.push(self.out.len()); self.lead = true; }
    fn end(&mut self, open: &str, tail: &str) {
        let sp = self.out.len() - self.out.trim_end_matches(' ').len();
        let spaces = self.out.split_off(self.out.len() - sp);
        if self.opens.pop().is_some_and(|p| p == self.out.len()) { let l = self.out.len() - open.len(); self.out.truncate(l); } else { self.out.push_str(tail); }
        self.out.push_str(&spaces);
    }
    // event: обработать один токен. Сначала - особые случаи: пропуск
    // содержимого (skip), формулы (KaTeX/MathJax/Gemini - берётся TeX из
    // аннотации или атрибута data-math и превращается в \\( .. \\) или \\[ .. \\]),
    // затем обычные теги через open/close.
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
    // open: реакция на ОТКРЫВАЮЩИЙ тег. Что во что превращается:
    //  h1..h6 -> "# " .. "###### "; p/div -> перенос; br -> перенос строки;
    //  hr -> "---"; ul/ol/li -> пункты "* " / "1. "; input checkbox -> "[ ] " /
    //  "[x] "; blockquote -> "> "; pre -> блок кода ```; b/strong -> **; i/em -> *;
    //  del/s -> ~~; u -> <u>; code/kbd -> `; a -> [текст](адрес); img ->
    //  ![alt](src); table/tr/td/th -> таблица Markdown. Теги script, style, svg,
    //  button и т.п. игнорируются вместе с содержимым.
    fn open(&mut self, n: &str, a: &[(String, String)]) {
        let attr = |k: &str| a.iter().find(|x| x.0 == k).map(|x| x.1.as_str());
        if matches!(n, "script" | "style" | "svg" | "button" | "template" | "noscript" | "select" | "head") { self.skip = Some((n.to_string(), 1)); return; }
        if matches!(n, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "hr" | "ul" | "ol" | "a" | "img" | "pre" | "code" | "b" | "strong" | "i" | "em" | "del" | "s" | "u" | "blockquote" | "table") { self.semantic = true; }
        // Внутри блока кода разметка не нужна: только переносы и язык (class="language-xxx").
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
            // Блок кода <pre>: убираем подписи кнопок шапки ("copy", "копировать" и
            // т.д.), подпись языка отдельной строкой переносим в ```язык.
            // ЧТО МОЖНО МЕНЯТЬ: список слов кнопок в замыкании ui(...) - добавьте
            // подписи кнопок других сайтов.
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
                let h = attr("href").filter(|h| !h.starts_with('#') && !h.to_lowercase().starts_with("javascript:")).map(|h| h.replace(' ', "%20").replace('(', "%28").replace(')', "%29"));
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
    // close: реакция на ЗАКРЫВАЮЩИЙ тег: закрывает блок кода (подпись языка из
    // первой строки), расставляет закрывающие маркеры (**, *, ~~, `, ссылка),
    // собирает ячейки и всю таблицу: строки вида "| a | b |" и линия "| --- | --- |"
    // после первой строки.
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
// chat_unwrap: частный случай - выделение мышью в чате ИИ: ответ лежит
// внутри пункта "2." без текста и с пустым "####". Убираем номер пункта и
// отступ в 3 пробела.
// Мышиное выделение в чате: ответ лежит внутри пункта "2." без текста и с пустым "####"; убираем маркер и отступ в 3 пробела.
fn chat_unwrap(s: &str) -> String {
    let ls: Vec<&str> = s.split('\n').collect();
    let Some(i) = ls.iter().position(|l| { let l = l.trim_end(); l.len() > 1 && l.ends_with('.') && l[..l.len() - 1].bytes().all(|b| b.is_ascii_digit()) }) else { return s.to_string() };
    let rest = ls[i + 1..].iter().filter(|l| l.trim() != "####").map(|l| l.strip_prefix("   ").unwrap_or(l));
    ls[..i].iter().copied().chain(rest).collect::<Vec<_>>().join("\n")
}
// html_to_md: главная функция преобразования: токены -> Md -> строка.
// Возвращает None, если не было смысловых тегов (тогда вставится обычный текст).
fn html_to_md(h: &str) -> Option<String> {
    let mut m = Md::default();
    for t in tokens(h) { m.event(t); }
    let s = chat_unwrap(m.out.trim());
    (m.semantic && !s.is_empty()).then_some(s)
}

// ===== open_url: открыть ссылку в браузере (Ctrl+клик) =====
// Обычный клик только ставит каретку (случайно ничего не запускается).
// Открываются только адреса http/https и www.: ShellExecute иначе запустил бы
// и file:, и .exe из текста заметки - это защита.
// Ctrl+клик по ссылке открывает её в браузере (обычный клик ставит каретку: случайно ничего не запускается). Только http/https:
// ShellExecute запустил бы и file:, и .exe из текста заметки. Вики-ссылки ждут дерева файлов. Использует снимок PREV, он синхронен с экраном.
fn open_url(u: &str) -> bool {
    let u = if u.starts_with("www.") { format!("https://{u}") } else { u.to_string() };
    let ok = u.starts_with("http://") || u.starts_with("https://");
    if ok { unsafe { ShellExecuteW(0, w("open").as_ptr(), w(&u).as_ptr(), null(), null(), 1); } } // SW_SHOWNORMAL
    ok
}
// ===== toggle: переключить чекбокс "[ ]" <-> "[x]" =====
// Вызывается кликом по квадратику. Меняет ОДИН символ (пробел <-> x) и
// перекрашивает только текст этого пункта - без полной перестилизации,
// чтобы не было дёрганья. Выполненный пункт получает стиль T_DONE
// (приглушён и зачёркнут). После правки включается таймер автосохранения №5
// (1000 мс). Возвращает true, если клик обработан.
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
        // При снятии галки текст пункта перекрашивается заново: те же правила
        // инлайн-разметки, что в restyle (код, жирный, курсив, зачёркнутый,
        // выделение, ссылки).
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
// ===== del_br: удаление тега <br> одним нажатием =====
// Backspace/Delete рядом с "<br>" удаляет тег целиком (иначе остаётся
// видимый обломок "<br"). Возвращает true, если удалила тег.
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
// ===== cell_hit / cell_click: клик в таблице =====
// Определяют, куда в таблице кликнули (по ширинам столбцов и высоте строки
// текста): ссылка в ячейке открывается, иначе каретка ставится в исходный
// текст ячейки под курсором (в ближайшую границу символа). Раскладка та же,
// что при рисовании (table_fit).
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
// cell_click: поставить каретку по клику в ячейку; true, если получилось.
fn cell_click(h: isize, ps: usize, p: [i32; 2], r: [i32; 2]) -> bool {
    match cell_hit(h, ps, p, r, false) { Some(Ok((o, ..))) => { send(EM_EXSETSEL, 0, &[o, o] as *const [i32; 2] as isize); true } _ => false }
}
// row_at: строка таблицы под точкой окна (начало абзаца) и позиция символа
// под ней.
// Строка таблицы под точкой клиентских координат (начало абзаца) и позиция символа под ней.
fn row_at(h: isize, p: [i32; 2]) -> (usize, Option<usize>) {
    let ci = unsafe { SendMessageW(h, EM_CHARFROMPOS, 0, [p[0], p[1]].as_ptr() as isize) }.max(0) as usize;
    let ps = PREV.try_lock().ok().and_then(|pr| { let t = &pr.0; let ps = pstart(t, ci); cells(t, ps, eol(t, ps)).map(|_| ps) });
    (ci, ps)
}
// Выделение мышью в таблице: клик ставит каретку в ячейку, протяжка тянет выделение от неё по исходному тексту (скрытые строки RichEdit сам по мыши не выделит), двойной щелчок выделяет текст ячейки.
// ==========================================================================
//  ЧАСТЬ 3 из 4: мышь в таблицах, меню, картинки, поиск, подсказки и т.п.
// ==========================================================================
// ===== МЫШЬ И ВЫДЕЛЕНИЕ В ТАБЛИЦАХ =====
// Выделение мышью в таблице: клик ставит каретку в ячейку, протяжка тянет
// выделение по исходному тексту (строки таблицы в RichEdit скрыты и сами
// по мыши не выделятся), двойной щелчок выделяет текст ячейки.
// DANCH - откуда началась протяжка (-1 - не идёт). DSEL, DLO, DHI - режим
// "протяжка идёт": выделение (от DLO до DHI) считается только для рисования.
static DANCH: AtomicI32 = AtomicI32::new(-1);
static DSEL: AtomicBool = AtomicBool::new(false); static DLO: AtomicUsize = AtomicUsize::new(0); static DHI: AtomicUsize = AtomicUsize::new(0);
// ===== drag_sel: перерисовать область протяжки =====
// Пока кнопка мыши зажата, не перестилизуем весь текст (это дёргало таблицу),
// а перерисовываем только затронутые строки. Настоящая перестилизация -
// один раз после отпускания кнопки.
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
// ===== table_mouse: обработка мыши над таблицей =====
// Принимает сообщение m: 0x200 = WM_MOUSEMOVE (движение), 0x202 =
// WM_LBUTTONUP (отпустили левую кнопку), 0x203 = WM_LBUTTONDBLCLK (двойной
// щелчок). Возвращает true, если сообщение обработано здесь (дальше не идёт).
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
// ===== list_enter: Enter в списке =====
// В строке списка ("-", "*", "+", "- [ ]", "1.") Enter создаёт новый пункт с
// тем же маркером (у задачи - пустой квадрат, у нумерации - следующий
// номер). Enter на ПУСТОМ пункте убирает маркер (выход из списка).
// Если это не список - возвращает false, и Enter работает как обычно.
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
// ===== new_table: кнопка "Таблица" =====
// Вставляет заготовку 2x2: пустая шапка, разделитель "| --- | --- |" и одна
// строка; каретка встаёт в первую ячейку шапки.
// ЧТО МОЖНО МЕНЯТЬ: текст в insert(...) - заготовка таблицы (например,
// больше столбцов: добавьте "  |" в каждую строку и " --- |" в разделитель).
// Кнопка "Таблица": 2 столбца, пустая шапка и одна строка; каретка в первой ячейке шапки. Если каретка не в начале строки, таблица начинается с новой строки.
fn new_table() {
    let (t, c) = (get_editor_text(), sel()[0].max(0) as usize);
    let c = c.min(t.len());
    let at_start = c == 0 || t[c - 1] == 13;
    insert(&format!("{}|  |  |\n| --- | --- |\n|  |  |\n", if at_start { "" } else { "\n" }));
    set_sel(c + (!at_start) as usize + 2, c + (!at_start) as usize + 2);
}
// ===== checklist: кнопка "Задачи" =====
// На выделенных строках ставит "- [ ] " (если уже есть - снимает).
// Кнопка списка задач: на выделенных строках ставит или снимает "- [ ] ".
fn checklist() {
    let (t, r) = (get_editor_text(), sel());
    let ps = pstart(&t, r[0].max(0) as usize);
    let pe = eol(&t, (r[1].max(0) as usize).max(ps).min(t.len()));
    let o = String::from_utf16_lossy(&t[ps..pe]);
    let n = o.split('\r').map(|l| l.strip_prefix("- [ ] ").or(l.strip_prefix("- [x] ")).map_or(format!("- [ ] {l}"), str::to_string)).collect::<Vec<_>>().join("\n");
    set_sel(ps, pe); insert(&n); set_sel(ps, ps + n.encode_utf16().count());
}
// in_table_row: стоит ли каретка в строке таблицы (true/false).
fn in_table_row() -> bool {
    let Ok(p) = PREV.try_lock() else { return false };
    let c = (sel()[0].max(0) as usize).min(p.0.len());
    let ps = pstart(&p.0, c);
    cells(&p.0, ps, eol(&p.0, ps)).is_some()
}
// ===== table_edit: добавить/удалить строку или столбец таблицы =====
// col = true - столбец, false - строка; del = true - удалить. Вызывается из
// контекстного меню таблицы. Группа строк разбирается в матрицу ячеек,
// выравнивается по числу столбцов шапки, правится и записывается обратно
// ОДНОЙ заменой (один шаг Ctrl+Z). Шапку и разделитель удалять нельзя.
// Каретка после правки - в новой пустой ячейке.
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
// ===== table_enter: Enter в ячейке таблицы =====
// Каретка переходит в тот же столбец следующей строки (разделитель
// пропускается); в последней строке добавляется новая строка. Как в Obsidian.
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
        let at = if let Some(r) = row { send(EM_EXSETSEL, 0, [pos as i32; 2].as_ptr() as isize); insert(&r); caret } else { pos };
        send(EM_EXSETSEL, 0, [at as i32; 2].as_ptr() as isize);
        true
    })
}
// ===== КОНТЕКСТНЫЕ МЕНЮ (правая кнопка мыши) =====
// Меню по ПКМ: пункты таблицы (над таблицей) и обычные пункты буфера. Каретка ставится под курсор, если клик вне выделения (как в стандартном меню).
// lParam - экранные координаты (-1 при вызове с клавиатуры: тогда берём позицию мыши и текущую строку).
// ===== img_menu: меню картинки =====
// Пункты: "Открыть в просмотрщике", "Показать в Проводнике", разделитель,
// "Удалить" (файл уходит в корзину, строка-ссылка удаляется из заметки).
// ЧТО МОЖНО МЕНЯТЬ: тексты пунктов - в массиве в строке с AppendMenuW.
// Число 1/2/3 - номер команды (id).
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
// ===== ctx_menu: контекстное меню текста (ПКМ) =====
// Параметр lp - экранные координаты клика (-1 при вызове с клавиатуры).
// Логика: если клик по картинке - меню картинки; иначе при клике вне
// выделения каретка ставится под курсор (в таблице - в ячейку); затем
// строится меню с пунктами таблицы (если мы в таблице) и обычными
// (Вырезать, Копировать, Вставить, Отменить, Выделить всё, Открыть ссылку).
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
    let tbl = if kb { in_table_row() } else { PREV.try_lock().ok().is_some_and(|pr| { let ps = pstart(&pr.0, ci as usize); cells(&pr.0, ps, eol(&pr.0, ps)).is_some() }) };
    if !kb { // клик вне выделения: каретка под курсор (в таблице - в ячейку). Строка таблицы скрыта (1 пт): "внутри выделения" там проверяем по позиции в тексте ячейки, иначе выделение сбрасывалось и "Копировать" было недоступно
        let ps = PREV.try_lock().ok().map_or(0, |pr| pstart(&pr.0, ci as usize));
        let (x, y) = pos(ps);
        let at = if tbl { match cell_hit(h, ps, p, [x, y], false) { Some(Ok((o, ..))) => o, _ => ci } } else { ci };
        // Если клик вне выделения: в таблице ставим каретку в ячейку под курсором,
        // иначе в обычное место под курсором (ci).
        if !(lo != hi && (lo..=hi).contains(&at)) { if tbl { cell_click(h, ps, p, [x, y]); } else { send(EM_EXSETSEL, 0, [ci; 2].as_ptr() as isize); } }
    }
    let s = sel();
    // has - есть ли выделение (для пунктов "Вырезать"/"Копировать").
    let has = s[0] != s[1];
    // ===== СОСТАВ МЕНЮ =====
    // items - пункты: (номер команды, текст, доступен ли). Номер 0 - разделитель.
    // ЧТО МОЖНО МЕНЯТЬ: тексты в кавычках - подписи пунктов ("Открыть в
    // браузере", "Добавить строку", "Добавить колонку", "Удалить строку",
    // "Удалить колонку", "Отменить", "Вырезать", "Копировать", "Вставить",
    // "Выделить всё"). "Вставить" доступно, если в буфере есть текст/файлы/картинка.
    let mut items: Vec<(usize, &str, bool)> = vec![];
    if lk.is_some() { items.extend([(10, "Открыть в браузере", true), (0, "", true)]); }
    if tbl { items.extend([(1, "Добавить строку", true), (2, "Добавить колонку", true), (8, "Удалить строку", true), (9, "Удалить колонку", true), (0, "", true)]); }
    items.extend([(6, "Отменить", send(EM_CANUNDO, 0, 0) != 0), (0, "", true), (3, "Вырезать", has), (4, "Копировать", has), (5, "Вставить", unsafe { [13u32, 8, 15, RegisterClipboardFormatW(w("PNG").as_ptr())].iter().any(|&f| IsClipboardFormatAvailable(f) != 0) }), (7, "Выделить всё", true)]);
    // Создаём всплывающее меню, показываем на месте клика (TrackPopupMenu
    // вернёт номер выбранной команды) и выполняем: 1/2/8/9 - правка таблицы,
    // 3 вырезать, 4 копировать, 5 вставить, 6 отменить, 7 выделить всё (0..-1),
    // 10 открыть ссылку в браузере.
    unsafe {
        let mn = CreatePopupMenu();
        for (id, t, on) in items { AppendMenuW(mn, if id == 0 { 0x800 } else if on { 0 } else { 1 }, id, w(t).as_ptr()); } // MF_SEPARATOR / MF_GRAYED
        let c = TrackPopupMenu(mn, 0x102, sp[0], sp[1], 0, h, null()); // TPM_RETURNCMD | TPM_RIGHTBUTTON
        DestroyMenu(mn);
        match c { 1 => { table_edit(false, false); } 2 => { table_edit(true, false); } 8 => { table_edit(false, true); } 9 => { table_edit(true, true); } 3 => { send(WM_CUT, 0, 0); } 4 => { send(WM_COPY, 0, 0); } 5 => { send(WM_PASTE, 0, 0); } 6 => { send(WM_UNDO, 0, 0); } 7 => { send(EM_EXSETSEL, 0, [0, -1].as_ptr() as isize); } 10 => { if let Some(u) = &lk { open_url(u); } } _ => {} }
    }
}
// ==========================================================================
// ===== КАРТИНКИ (как в Obsidian) =====
// Строка, целиком состоящая из ![[имя.png|300]] или ![alt|300](путь/имя.png),
// показывается картинкой. Декодирует и масштабирует Windows (WIC), рисует
// decorate. Число после | - ширина (или ширина x высота) в пикселях.
// Картинки ищутся ТОЛЬКО в папке "вложенные файлы" рядом с заметкой.
// Ограничения: форматы без кодека в Windows (HEIC, AVIF) не покажутся; SVG
// не поддерживается; когда каретка в строке, видна исходная запись.
// ----- Картинки (как в Obsidian): строка целиком из ![[имя.png|300]] или ![alt|300](путь/имя.png). Декодирует и масштабирует WIC, рисует decorate. -----
// Вставка из буфера: файл "Pasted image ГГГГММДДЧЧММСС.png" в папку вложений рядом с заметкой и ![[имя]] в текст.
// shortcut: форматы WIC без кодека в системе (HEIC, AVIF без расширений Microsoft Store) не покажутся; SVG не поддержан; при каретке в строке видна только исходная запись.
// IMG_EXT: допустимые расширения картинок. ЧТО МОЖНО МЕНЯТЬ: добавьте
// расширение (нужен кодек в Windows).
const IMG_EXT: [&str; 14] = ["png", "jpg", "jpeg", "gif", "bmp", "webp", "avif", "heic", "heif", "tif", "tiff", "ico", "jxr", "wdp"];
// ImgCache: кэш готовых картинок по (файл, ширина окна, заданные размеры).
// HBITMAP = 0 значит "не открылась".
type ImgCache = HashMap<(PathBuf, [i32; 3]), (i32, i32, isize)>; // готовые битмапы по (файл, [макс. ширина, ширина, высота]); HBITMAP 0 - не открылась
// IDRAG - картинка, у которой тянут угол (меняют размер); SCRT - цель плавной
// прокрутки; IMGS - сам кэш картинок.
static IDRAG: AtomicUsize = AtomicUsize::new(usize::MAX); // картинка, у которой тянут угол
static SCRT: AtomicI32 = AtomicI32::new(-1); // цель плавной прокрутки (px), -1 - не идёт
static IMGS: LazyLock<Mutex<ImgCache>> = LazyLock::new(Default::default);
// img_clear: очистить кэш картинок и освободить память битмапов.
fn img_clear() { let mut c = IMGS.lock().unwrap(); for (_, b) in c.drain() { if b.2 != 0 { unsafe { DeleteObject(b.2); } } } }
// pct_dec: раскодировать %20, %D0... в ссылках (процентное кодирование).
fn pct_dec(s: &str) -> String {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() { if b[i] == b'%' && let Some(Ok(v)) = b.get(i + 1..i + 3).map(|h| u8::from_str_radix(std::str::from_utf8(h).unwrap_or("zz"), 16)) { o.push(v); i += 3; } else { o.push(b[i]); i += 1; } }
    String::from_utf8_lossy(&o).into_owned()
}
// guid: превратить текстовый GUID "xxxxxxxx-xxxx-..." в 16 байт для COM
// (первые три группы идут в обратном порядке байт).
fn guid(s: &str) -> [u8; 16] {
    let h: Vec<u8> = s.replace('-', "").as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect();
    let mut g = [0u8; 16];
    g[..4].copy_from_slice(&[h[3], h[2], h[1], h[0]]); g[4..6].copy_from_slice(&[h[5], h[4]]); g[6..8].copy_from_slice(&[h[7], h[6]]); g[8..].copy_from_slice(&h[8..]);
    g
}
// ===== img_ref: разобрать строку-картинку =====
// Возвращает (имя файла, ширина, высота) или None, если строка - не
// картинка. Понимает ![[имя|300]], ![[имя|300x200]] и ![alt|300](путь).
// Адреса http и неизвестные расширения не подходят.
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
// ===== ATT: папка вложений =====
// ЧТО МОЖНО МЕНЯТЬ: имя папки "вложенные файлы" (рядом с заметкой). Если
// измените - уже существующие вложения нужно перенести в новую папку.
// img_find: найти файл картинки по имени ТОЛЬКО в этой папке (чужие
// файлы из других мест не подтянутся). att_dir: путь к папке вложений
// (создаёт, если нет).
// Жёсткая привязка: только папка вложений рядом с заметкой (как в Obsidian: "в подпапке текущей папки"), без поиска по хранилищу - чужие файлы не подтянутся.
const ATT: &str = "вложенные файлы";
fn img_find(target: &str) -> Option<PathBuf> {
    let p = CUR.lock().unwrap().as_ref()?.parent()?.join(ATT).join(target.rsplit('/').next()?);
    p.is_file().then_some(p)
}
// (att_dir - см. описание выше)
fn att_dir() -> Option<PathBuf> { let d = CUR.lock().unwrap().as_ref()?.parent()?.join(ATT); std::fs::create_dir_all(&d).ok()?; Some(d) }
// drop_files: получить список файлов из события перетаскивания (Drag&Drop).
// clip_files: список файлов из буфера обмена (формат CF_HDROP = 15).
fn drop_files(hd: isize) -> Vec<PathBuf> {
    unsafe { (0..DragQueryFileW(hd, u32::MAX, null_mut(), 0)).map(|i| { let mut b = [0u16; 520]; let l = DragQueryFileW(hd, i, b.as_mut_ptr(), 520) as usize; PathBuf::from(String::from_utf16_lossy(&b[..l])) }).filter(|p| p.is_file()).collect() }
}
// (clip_files - см. выше)
fn clip_files() -> Vec<PathBuf> { unsafe { if OpenClipboard(MAIN.load(Relaxed)) == 0 { return vec![]; } let h = GetClipboardData(15); let v = if h != 0 { drop_files(h) } else { vec![] }; CloseClipboard(); v } } // CF_HDROP
// ===== attach: добавить файлы во вложения =====
// Копирует файлы в папку вложений (если имя занято - "имя 1.ext", "имя 2.ext")
// и возвращает строки ![[имя]] для вставки. Без открытой заметки - ничего.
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
// ===== img_at: какая картинка под точкой мыши =====
// Обходит видимые строки так же, как decorate, и возвращает (начало и конец
// абзаца, прямоугольник картинки, путь к файлу) или None. Нужна для
// правого клика, клика на угол, двойного клика.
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
// img_lh: оценка высоты строки с картинкой у последнего абзаца документа
// (следующей строки нет): обычная строка + высота картинки + 6 px; у скрытой
// ссылки - 4 px.
// У последнего абзаца документа следующей строки нет и высоту (строка текста + промежуток под картинку) узнать не у чего: берём оценку - обычная строка, у скрытой ссылки 4 px.
fn img_lh(h: isize, shown: bool, ih: i32) -> i32 { (if shown { (base_pt() * 1.4 * unsafe { GetDpiForWindow(h) }.max(96) as f32 / 72.0) as i32 } else { px(h, 4) }) + ih + 6 }
// img_corner: попал ли курсор в правый нижний угол картинки (30 x 30 px) -
// за него можно тянуть, чтобы менять ширину. ЧТО МОЖНО МЕНЯТЬ: число 30.
// Правый нижний угол картинки (14 px) - тянуть, чтобы менять ширину.
fn img_corner(r: &[i32; 4], p: [i32; 2]) -> bool { p[0] >= r[2] - 30 && p[1] >= r[3] - 30 }
// ===== img_resize: записать новую ширину картинки =====
// Меняет в ссылке число после "|" (ширина в пикселях; делится на масштаб
// экрана, чтобы совпадать с Obsidian). Минимальная ширина - 24 px
// (ЧТО МОЖНО МЕНЯТЬ: число 24).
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
// ===== img_load: загрузить и подготовить картинку =====
// Возвращает (ширина, высота, HBITMAP): картинка нужного размера (заданного
// в ссылке или натурального, но не шире окна maxw). Используется
// Windows Imaging Component (WIC): создаём фабрику, декодер файла, берём
// кадр, конвертируем в 32-битный формат BGRA, масштабируем качественным
// фильтром Fant, копируем пиксели в битмап. Результат кэшируется.
// Кэш: не больше 48 картинок и 64 МБ (число 48 и "64 << 20" - ЧТО МОЖНО
// МЕНЯТЬ); при превышении сбрасывается целиком.
// Номера методов COM (3, 7, 8, 10, 11, 13) - из документации WIC; менять
// не нужно.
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
// ===== paste_image: вставка картинки из буфера =====
// Берёт PNG (или DIB, добавив заголовок BMP), сохраняет как "Pasted image
// ГГГГММДДЧЧММСС.png" в папку вложений и возвращает имя для ссылки ![[имя]].
fn paste_image() -> Option<String> {
    let (d, ext) = clip_raw(unsafe { RegisterClipboardFormatW(w("PNG").as_ptr()) }).map(|b| (b, "png")).or_else(|| clip_raw(8).filter(|d| d.len() > 40).map(|d| { // CF_DIB: добавляем 14-байтный заголовок BMP
        let u = |a: usize| u32::from_le_bytes(d[a..a + 4].try_into().unwrap());
        // (Продолжение paste_image: если в буфере картинка в формате DIB, к ней
        // дописывается 14-байтный заголовок BMP, чтобы получился обычный .bmp файл.)
        let bc = u16::from_le_bytes([d[14], d[15]]) as u32;
        let off = 14 + u(0) + if bc <= 8 { (if u(32) == 0 { 1 << bc } else { u(32) }) * 4 } else if u(16) == 3 && u(0) == 40 { 12 } else { 0 };
        ([&b"BM"[..], &(14 + d.len() as u32).to_le_bytes(), &[0; 4], &off.to_le_bytes(), &d].concat(), "bmp")
    }))?;
    // Берём текущее время (GetLocalTime) и составляем имя файла. ЧТО МОЖНО
    // МЕНЯТЬ: текст "Pasted image" в format! - префикс имён вставленных картинок.
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(&mut t); }
    let name = format!("Pasted image {:04}{:02}{:02}{:02}{:02}{:02}.{ext}", t[0], t[1], t[3], t[4], t[5], t[6]);
    std::fs::write(att_dir()?.join(&name), d).ok()?;
    // Очищаем кэш картинок и возвращаем имя файла.
    img_clear();
    Some(name)
}
// ===== ПЕРЕИМЕНОВАНИЕ: ПЕРЕПИСЫВАНИЕ ССЫЛОК =====
// Как в Obsidian: при переименовании файла ссылки на него во всех заметках
// корня переписываются ([[имя]], ![[имя.png|300]], [т](путь/имя.png)); папки
// и алиасы в ссылках сохраняются. Ограничение: при переименовании ПАПКИ пути
// в ссылках не обновляются.
//
// edit_between(текст, "[[", "]]", f): найти все куски между открывающим и
// закрывающим маркерами (в пределах одной строки) и заменить их результатом f.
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
// ===== relink(старый_путь, новый_путь) =====
// Обходит все .md файлы корня (стеком папок), заменяет ссылки вики и обычные
// ссылки на переименованный файл, записывает изменённые файлы безопасной
// записью. Если изменилась открытая заметка - она перечитывается.
// Вложенные функции: wiki - правит "[[каталог/имя#раздел|алиас]]"; link -
// правит "(путь)" и "(<путь с пробелами>)".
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
            if out != txt && write_atomic(&p, out.as_bytes()).is_ok() && cur.as_ref() == Some(&p) { *CUR.lock().unwrap() = None; open_file(p); }
        }
    }
    img_clear();
}
// ===== ОБРАБОТКА КЛИКОВ ПО ТЕКСТУ (hit_at и др.) =====
// Что находится под курсором, определяется по тексту и позиции символа
// (EM_CHARFROMPOS), а не по запомненным прямоугольникам - они устаревали бы
// при прокрутке. COPIED - блок кода с зелёной галкой на кнопке; LTIP, LLNK,
// TIP - подсказка с адресом ссылки.
// Всё определяется по тексту и позиции (EM_CHARFROMPOS), а не по запомненным прямоугольникам: они устаревали при прокрутке. Общий разбор для клика и для курсора-руки.
static COPIED: AtomicUsize = AtomicUsize::new(usize::MAX); // блок кода, у которого на кнопке копирования сейчас галка (начало блока)
static LTIP: AtomicIsize = AtomicIsize::new(0); // подсказка с адресом ссылки
static LLNK: Mutex<Option<String>> = Mutex::new(None); // ссылка под курсором при последнем движении мыши
static TIP: Mutex<Vec<u16>> = Mutex::new(Vec::new()); // текст подсказки: указатель на него живёт до следующего запроса
// A - что нашли под курсором: Row - строка таблицы, Check - чекбокс, Url -
// ссылка, Fold - значок свёртки, Copy - кнопка копирования блока кода.
enum A { Row(usize), Check(usize), Url(String), Fold(usize), Copy(usize) }
// ===== hit_at: что под точкой p =====
// Проверяет по порядку: кнопка копирования блока кода; значок свёртки слева
// от заголовка; строка таблицы; квадратик чекбокса; ссылка ([текст](адрес) или
// голый адрес). Возвращает вариант A или None.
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
// link_at: адрес ссылки под точкой (в тексте или в ячейке таблицы) - для
// подсказки и пункта меню "Открыть в браузере".
// Адрес ссылки под точкой p: в тексте или в ячейке таблицы (для подсказки и пункта меню).
fn link_at(h: isize, p: [i32; 2]) -> Option<String> {
    match hit_at(h, p)? { A::Url(u) => Some(u), A::Row(ps) => { let (x, y) = pos(ps); match cell_hit(h, ps, p, [x, y], true) { Some(Err(u)) => Some(u), _ => None } } _ => None }
}
// ===== copy_code: кнопка "копировать" блока кода =====
// Кладёт код БЕЗ ограждений ``` в буфер; на кнопке на 1.2 секунды появляется
// галка (таймер №6, 1200 мс - ЧТО МОЖНО МЕНЯТЬ: число 1200).
// Код блока без ограждений - в буфер; на кнопке на секунду появляется галка.
fn copy_code(ps: usize) -> bool {
    let end = FENCES.try_lock().ok().and_then(|f| f.iter().find(|u| u.0 == ps).map(|u| u.1));
    let Some(c) = end.and_then(|e| PREV.try_lock().ok().map(|p| { let (a, b) = (eol(&p.0, ps) + 1, pstart(&p.0, e).saturating_sub(1)); p.0[a.min(b)..b].to_vec() })) else { return false };
    clip_md(&c);
    COPIED.store(ps, Relaxed);
    unsafe { InvalidateRect(RICH.load(Relaxed), &copy_at(ps), 0); SetTimer(MAIN.load(Relaxed), 6, 1200, 0); }
    true
}
// ===== link_click: обработка левого клика =====
// Ctrl+клик по ссылке открывает её; обычный клик ставит каретку (в таблице -
// в ячейку); клик по чекбоксу переключает его; по значку свёртки - сворачивает;
// по кнопке - копирует код.
// Ссылка открывается только по Ctrl+клику, обычный клик ставит каретку (в ячейке таблицы - в текст под курсором).
fn link_click(h: isize, lp: isize, ctrl: bool) -> bool {
    let p = xy(lp);
    match hit_at(h, p) {
        Some(A::Row(ps)) => { let (x, y) = pos(ps); match ctrl.then(|| cell_hit(h, ps, p, [x, y], true)).flatten() { Some(Err(u)) => open_url(&u), _ => cell_click(h, ps, p, [x, y]) } }
        Some(A::Check(i)) => toggle(i), Some(A::Fold(ps)) => { toggle_fold(ps); true } Some(A::Copy(ps)) => copy_code(ps), Some(A::Url(u)) => ctrl && open_url(&u), None => false,
    }
}
// hand: показывать ли курсор-руку: над ссылками, чекбоксами, значками свёртки.
// Рука там, где клик что-то делает: ссылка в тексте и в ячейке, флажок задачи, значок свёртки.
fn hand(h: isize, p: [i32; 2]) -> bool {
    match hit_at(h, p) { Some(A::Row(ps)) => { let (x, y) = pos(ps); matches!(cell_hit(h, ps, p, [x, y], true), Some(Err(_))) } Some(_) => true, None => false }
}
// ===== rich_proc: ПЕРЕХВАТ СООБЩЕНИЙ ПОЛЯ ВВОДА =====
// Программа "подклассирует" RichEdit: все сообщения к нему сначала попадают
// сюда. Мы обрабатываем своё, остальное отдаём настоящему RichEdit через
// CallWindowProcW. Что обрабатывается:
//  * копирование/вырезание (WM_COPY/WM_CUT) -> наш Markdown в буфер;
//  * вставка (WM_PASTE) -> наша paste();
//  * WM_DROPFILES (0x233) - файлы, перетащенные в окно: идут во вложения;
//  * WM_TIMER 77 - плавная прокрутка колёсика (шаг 30% оставшегося пути;
//    ЧТО МОЖНО МЕНЯТЬ: число 3 / 10 в d * 3 / 10 - скорость);
//  * WM_MOUSEMOVE (0x200) - подсказка с адресом ссылки;
//  * WM_LBUTTONDOWN - клики по картинке (угол - изменение размера), по
//    таблице, чекбоксу, ссылке, значку свёртки;
//  * WM_LBUTTONUP (0x202) - конец протяжки угла картинки;
//  * WM_SETCURSOR (0x20) - курсор: стрелка-диагональ у угла картинки (32642),
//    рука над ссылкой (32649);
//  * WM_CONTEXTMENU - контекстное меню;
//  * WM_PAINT - даём RichEdit нарисоваться, затем вызываем decorate;
//  * 0x7 (WM_SETFOCUS) - заново отключаем родную каретку, где нужно.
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

// ==========================================================================
// ===== ИНТЕРФЕЙС: панель кнопок, дерево заметок, разделитель =====
// Панель кнопок - собственный класс окна (JotBar), рисуется в памяти. Дерево
// - стандартный элемент SysTreeView32. Между деревом и текстом - разделитель
// (его можно тянуть мышью).
// Глобальные переменные ниже: BAR/TREE/FIND - окна панели, дерева и поля
// поиска; SBW - ширина дерева; SEARCH - идёт ли поиск; HOT/PRESS - какая
// кнопка под курсором/нажата; BRUSH - кисть фона поля поиска; NODES - пути
// узлов дерева; ICONS - номера значков "файл" и "папка".
// ===== Интерфейс: панель кнопок (свой класс, рисует в память), дерево заметок (SysTreeView32), разделитель =====
// (BAR, TREE, FIND - дескрипторы окон панели, дерева, поля поиска.)
static BAR: AtomicIsize = AtomicIsize::new(0); static TREE: AtomicIsize = AtomicIsize::new(0); static FIND: AtomicIsize = AtomicIsize::new(0);
// ЧТО МОЖНО МЕНЯТЬ: SBW - ширина дерева при старте (240 пикселей при 100%
// масштаба). Меняется и перетаскиванием разделителя.
static SBW: AtomicI32 = AtomicI32::new(240); // ширина дерева (px при 96 dpi)
static SEARCH: AtomicBool = AtomicBool::new(false); static NOMATCH: AtomicBool = AtomicBool::new(false); static CURM: AtomicUsize = AtomicUsize::new(0);
static SRCH: [AtomicIsize; 4] = [AtomicIsize::new(0), AtomicIsize::new(0), AtomicIsize::new(0), AtomicIsize::new(0)]; // счётчик, вверх, вниз, закрыть
static SBOFF: AtomicBool = AtomicBool::new(false); static DRAG: AtomicBool = AtomicBool::new(false);
static HOT: AtomicI32 = AtomicI32::new(-1); static PRESS: AtomicI32 = AtomicI32::new(-1);
static BRUSH: AtomicIsize = AtomicIsize::new(0); // фон поля поиска по теме
static NODES: Mutex<Vec<(PathBuf, bool)>> = Mutex::new(Vec::new()); // пути узлов дерева (индекс - в lParam узла) и "дети загружены"
static ICONS: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)]; // индексы значков системного списка: файл, папка
// ===== BTNS: КНОПКИ ПАНЕЛИ ИНСТРУМЕНТОВ =====
// Каждая кнопка - четыре значения в скобках:
//    (код значка, цвет, номер команды, подсказка)
//  * код значка - символ из шрифта "Segoe MDL2 Assets" (например 0xE700 -
//    три полоски). Найти другие коды: поиск "Segoe MDL2 Assets icons";
//  * цвет значка - ВНИМАНИЕ: здесь обычный порядок 0xRRGGBB (красный-зелёный-
//    синий), в отличие от THEMES, где 0xBBGGRR. Например, 0xF0C83C - жёлтый;
//  * номер команды - что делает кнопка (обрабатывается в оконной процедуре,
//    четвёртая часть файла: 1 выбрать папку, 2 новая заметка, 3 заметка на
//    сегодня, 4 удалить, 5 показать разметку, 6/7 крупнее/мельче, 8 жирный,
//    9 курсив, 10 подчёркнутый, 11 зачёркнутый, 12 код, 13 выделение,
//    14 ссылка, 23 список задач, 21 таблица, 15 тема, 16 справка, 17 поверх
//    окон, 22 мини-режим, 19 поиск, 18 дерево);
//  * подсказка - текст при наведении (на русском, можно править).
// Строка (0, 0, 0, "") - промежуток между группами кнопок.
// КАК ДОБАВИТЬ КНОПКУ: вставьте новую строку с новым номером команды и
// обработайте этот номер в оконной процедуре. КАК УБРАТЬ: удалите строку.
// КАК ПОМЕНЯТЬ ЦВЕТ КНОПКИ: измените второе число (например, на 0xFF0000 -
// красный). Порядок строк = порядок слева направо.
// Кнопки: (глиф Segoe MDL2 Assets, цвет RGB, команда, подсказка); команда 0 - промежуток. Коды глифов сверены с learn.microsoft.com (segoe-ui-symbol-font), Strikethrough - проверить глазами.
const BTNS: &[(u16, u32, u16, &str)] = &[
    // Дерево, папка, [разделитель]; новая заметка, заметка на сегодня, удалить:
    (0xE700, 0xD0D0D0, 18, "Показать / скрыть дерево (Ctrl+.)"), (0xE838, 0xF0C83C, 1, "Выбрать папку заметок"), (0, 0, 0, ""),
    (0xE710, 0x4CCB6C, 2, "Новая заметка (Ctrl+N)"), (0xE787, 0x50B4E6, 3, "Заметка на сегодня"), (0xE74D, 0xF06464, 4, "Удалить в корзину (Del в дереве)"), (0, 0, 0, ""),
    (0xE890, 0xD0D0D0, 5, "Показать разметку"), (0xE8E8, 0x8C78F0, 6, "Крупнее"), (0xE8E7, 0x8C78F0, 7, "Мельче"), (0, 0, 0, ""),
    (0xE8DD, 0xF0B440, 8, "Жирный (Ctrl+B)"), (0xE8DB, 0xF05A5A, 9, "Курсив (Ctrl+I)"), (0xE8DC, 0x46C8E6, 10, "Подчёркнутый (Ctrl+U)"), (0xEDE0, 0xE664C8, 11, "Зачёркнутый"),
    (0xE943, 0x3CC8A0, 12, "Код"), (0xE7E6, 0xF0E63C, 13, "Выделение ==текст=="), (0xE71B, 0x50C8F0, 14, "Ссылка (Ctrl+K)"), (0xE73A, 0x78B4F0, 23, "Список задач"), (0xE80A, 0x78DC78, 21, "Таблица"), (0, 0, 0, ""),
    (0xE706, 0xF0D23C, 15, "Тема (Ctrl+T)"), (0xE897, 0x3CA0F0, 16, "Справка"), (0xE718, 0xF064B4, 17, "Поверх окон"), (0xE73F, 0x50C8B4, 22, "Мини-режим (крестик окна)"), (0xE721, 0xD0D0D0, 19, "Поиск (Ctrl+F)"),
// (конец списка кнопок)
];
// px(окно, n): перевести n пикселей (при 100% масштаба) в реальные пиксели
// с учётом DPI экрана. Используйте px(), когда задаёте размеры в коде.
fn px(h: isize, n: i32) -> i32 { n * unsafe { GetDpiForWindow(h) }.max(96) as i32 / 96 }
// rgb(c): поменять местами красный и синий каналы: из 0xRRGGBB в 0x00BBGGRR
// (формат, который хочет Windows). Так цвета кнопок можно писать привычно.
fn rgb(c: u32) -> u32 { (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 }
// mix(a, b, p): смешать цвета a и b (оба в формате Windows); p - процент
// второго цвета (0 - только a, 100 - только b). Используется для оттенков
// (например, фон кнопки под курсором).
fn mix(a: u32, b: u32, p: u32) -> u32 { (0..3).fold(0, |r, i| r | (((a >> (8 * i) & 255) * (100 - p) + (b >> (8 * i) & 255) * p) / 100) << (8 * i)) }
// on(id): "включена" ли кнопка-переключатель с этой командой (поиск, дерево,
// разметка, поверх окон) - такие кнопки подсвечиваются.
fn on(id: u16) -> bool { match id { 19 => SEARCH.load(Relaxed), 18 => !SBOFF.load(Relaxed), 5 => READ.load(Relaxed), 17 => PIN.load(Relaxed), _ => false } }
// ===== bar_rects: где расположены кнопки панели =====
// Для каждой записи BTNS считает прямоугольник. Размер кнопки - 34 пикселя
// (ЧТО МОЖНО МЕНЯТЬ: px(h, 34) - размер кнопок; px(h, 6) - левый отступ).
// Промежуток (команда 0) занимает треть ширины кнопки (bs / 3).
// Прямоугольники кнопок по индексу BTNS (у промежутка - пустой).
fn bar_rects(h: isize) -> Vec<[i32; 4]> {
    let (bs, mut x) = (px(h, 34), px(h, 6));
    BTNS.iter().map(|b| if b.2 == 0 { x += bs / 3; [x, 0, x, 0] } else { x += bs; [x - bs, 0, x, bs] }).collect()
}
// bar_hit: номер кнопки под курсором (-1, если никакой).
fn bar_hit(h: isize, lp: isize) -> i32 {
    let [x, y] = xy(lp);
    bar_rects(h).iter().position(|r| r[2] > r[0] && x >= r[0] && x < r[2] && y >= r[1] && y < r[3]).map_or(-1, |i| i as i32)
}
// ===== bar_paint: рисование панели кнопок =====
// Рисует в памяти и одним копированием выводит на экран (без мерцания).
// Фон панели - th(2) (цвет фона кода темы), нижняя тонкая линия.
// Значки - шрифтом "Segoe MDL2 Assets", размер = 46% высоты панели
// (ЧТО МОЖНО МЕНЯТЬ: число 46). Подсветка кнопки: включённая -
// mix(th(2), th(5), 28) (28% цвета ссылок), под курсором -
// mix(th(2), th(1), 14) (14% цвета текста). В светлой теме цвета
// значков затемняются на 30% (mix(.., 0, 30)).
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
        // Цикл по кнопкам: фон (если включена или под мышью) и значок.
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
// ===== bar_proc: окно панели кнопок (обработка мыши) =====
// Сообщения: 0x0F WM_PAINT - перерисовать; 0x14 WM_ERASEBKGND - фон не
// стираем (рисуем сами); 0x200 WM_MOUSEMOVE - наведение (запоминаем HOT и
// просим сообщение об уходе курсора); 0x2A3 WM_MOUSELEAVE - курсор ушёл;
// 0x201 WM_LBUTTONDOWN - нажали; 0x202 WM_LBUTTONUP - отпустили: если на той
// же кнопке, главному окну отправляется WM_COMMAND с номером команды.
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
// ===== bar_tips: всплывающие подсказки кнопок =====
// Создаёт окно подсказок и добавляет по одной подсказке на кнопку (текст
// берётся из BTNS). Максимальная ширина подсказки - px(bar, 320).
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
// ===== ПОЛЕ ЗАГОЛОВКА (имя заметки) =====
// Поле над текстом: имя файла без расширения. Enter или уход фокуса
// переименовывает файл; Esc возвращает прежнее имя. Текст заметки с ним
// не связан. TITLE - окно поля; TON - показано ли оно (есть открытая заметка).
// Раскладка: панель сверху, слева дерево, 5-px разделитель, справа редактор; поле поиска у правого края панели.
// Поле заголовка: имя файла без расширения. Enter или уход фокуса переименовывает файл; Esc возвращает прежнее имя. Текст заметки с ним не связан (Ctrl+A, Del его не трогают).
static TITLE: AtomicIsize = AtomicIsize::new(0); static TON: AtomicBool = AtomicBool::new(false);
// has_note: есть ли открытая заметка. note_stem: её имя без расширения.
// title_text: показать имя в поле. title_sync: обновить поле и, если оно
// появилось/исчезло, пересчитать раскладку.
fn has_note() -> bool { CUR.try_lock().is_ok_and(|c| c.is_some()) }
fn note_stem() -> String { CUR.try_lock().ok().and_then(|c| c.as_ref().map(|p| p.file_stem().unwrap_or_default().to_string_lossy().into_owned())).unwrap_or_default() }
fn title_text() { unsafe { SetWindowTextW(TITLE.load(Relaxed), w(&note_stem()).as_ptr()); } }
fn title_sync() { title_text(); let on = has_note(); if TON.swap(on, Relaxed) != on { layout(); } }
// find_item: найти узел дерева по пути файла (рекурсивный обход узлов).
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
// clean_name: очистить имя файла от символов, запрещённых в Windows
// ( \\ / : * ? " < > | ), управляющих символов, пробелов по краям и точки в конце.
// Имя файла из ввода: без запрещённых в Windows символов, пробелов по краям и точки в конце.
fn clean_name(s: &str) -> String { s.chars().filter(|c| !"\\/:*?\"<>|".contains(*c) && !c.is_control()).collect::<String>().trim().trim_end_matches('.').to_string() }
// ===== title_commit: применить новое имя заметки =====
// Переименовывает файл, если имя изменилось, не пусто и не занято (смена
// только регистра допустима). Перед переименованием сохраняет правки; после -
// переписывает ссылки на файл в других заметках (relink) и правит текст узла
// дерева на месте. Сообщение "такое имя уже есть" появится в заголовке окна.
fn title_commit() {
    let Some(old) = CUR.lock().unwrap().clone() else { return };
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(TITLE.load(Relaxed), b.as_mut_ptr(), 256) }.max(0) as usize;
    let name = clean_name(&String::from_utf16_lossy(&b[..n]));
    let new = old.with_file_name(format!("{name}.{}", old.extension().unwrap_or_default().to_string_lossy()));
    if name.is_empty() || new == old { return title_text(); }
    if new.exists() && new.to_string_lossy().to_lowercase() != old.to_string_lossy().to_lowercase() { title_text(); return set_title("такое имя уже есть"); } // смена только регистра - допустима
    if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); }
    if std::fs::rename(&old, &new).is_err() { return title_text(); }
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
// ===== layout: РАСКЛАДКА ОКНА =====
// Расставляет элементы: сверху панель кнопок (высота 34), под ней слева дерево
// (ширина SBW), затем разделитель 5 пикселей и справа редактор; поле поиска у
// правого края панели, поле заголовка над текстом. Вызывается при смене
// размера окна, показе/скрытии дерева, поиска, заголовка.
// ЧТО МОЖНО МЕНЯТЬ: px(m, 34) - высота панели; px(m, 5) - ширина разделителя;
// px(m, 26) - высота поля поиска/заголовка; .min(w / 2) - дерево не шире
// половины окна.
fn layout() {
    let m = MAIN.load(Relaxed);
    let mut rc = [0i32; 4];
    unsafe { GetClientRect(m, &mut rc); }
    let (w, h, bs) = (rc[2], rc[3], px(m, 34));
    let sb = if SBOFF.load(Relaxed) { 0 } else { px(m, SBW.load(Relaxed)).min(w / 2) };
    let x0 = if sb > 0 { sb + px(m, 5) } else { 0 };
    // Размеры: eh - высота поля поиска (26), sf - высота полосы поиска (38, если
    // поиск включён), tf - высота поля заголовка (46, если есть заметка).
    let (eh, on) = (px(m, 26), SEARCH.load(Relaxed));
    let sf = if on { px(m, 38) } else { 0 }; // полоса поиска над редактором
    let tf = if has_note() { px(m, 46) } else { 0 }; // поле заголовка (имя файла) над текстом
    // Расставляем окна (MoveWindow x, y, ширина, высота): панель кнопок сверху;
    // дерево слева (показывается, только если sb > 0); редактор справа ниже панели,
    // полосы поиска и заголовка; поле заголовка; элементы полосы поиска
    // (поле, счётчик, "вверх", "вниз", "закрыть").
    // ЧТО МОЖНО МЕНЯТЬ: числа в px(m, ...): 240 - ширина поля поиска, 130 -
    // ширина счётчика, 30 - ширина маленьких кнопок поиска, 14 и 24 - отступы
    // поля заголовка, 34 - высота поля заголовка.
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
// ===== apply_theme: применить тему к элементам вне RichEdit =====
// Цвета дерева (фон th(2), текст th(1)); системная тема окна
// "DarkMode_Explorer" (тёмная; имя не документировано Microsoft, работает
// с Windows 10 1809+) или "Explorer" (светлая); кисть фона поля поиска;
// перерисовка всех элементов.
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
// ==========================================================================
// ===== ДЕРЕВО ЗАМЕТОК =====
// tmsg(сообщение, wParam, lParam) - отправить сообщение дереву. Числа вида
// 0x110A, 0x1132 - сообщения TVM_... дерева (подписаны в комментариях рядом).
// ----- Дерево заметок -----
// (tmsg - отправка сообщений дереву.)
fn tmsg(m: u32, wp: usize, lp: isize) -> isize { unsafe { SendMessageW(TREE.load(Relaxed), m, wp, lp) } }
// ===== dir_items: содержимое папки для дерева =====
// Читает папку и возвращает (имя, путь, это папка?): только .md и .txt файлы
// и папки; скрытые (с точкой) и папка вложений (ATT) пропускаются; сначала
// папки, потом файлы, по алфавиту без учёта регистра.
// ЧТО МОЖНО МЕНЯТЬ: список расширений Some("md" | "txt") - добавьте
// другое расширение, чтобы дерево показывало и такие файлы.
fn dir_items(d: &std::path::Path) -> Vec<(String, PathBuf, bool)> {
    let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| {
        let (p, n) = (e.path(), e.file_name().to_string_lossy().into_owned());
        let dir = p.is_dir();
        (!n.starts_with('.') && n != ATT && (dir || matches!(p.extension().and_then(|x| x.to_str()), Some("md" | "txt")))).then(|| (if dir { n } else { p.file_stem().map_or(n, |s| s.to_string_lossy().into_owned()) }, p, dir))
    }).collect();
    v.sort_by_key(|x| (!x.2, x.0.to_lowercase()));
    v
}
// ===== tree_item: добавить узел в дерево =====
// Узел хранит индекс в списке NODES (в нём путь). У папки сразу показывается
// стрелка раскрытия, а содержимое грузится при раскрытии.
fn tree_item(parent: isize, text: &str, path: PathBuf, dir: bool) -> isize {
    let idx = { let mut n = NODES.lock().unwrap(); n.push((path, false)); n.len() - 1 };
    let (t, ic) = (w(text), ICONS[dir as usize].load(Relaxed));
    // TVIF_TEXT | IMAGE | PARAM | SELECTEDIMAGE | CHILDREN; у папки "есть дети": стрелка раскрытия появляется до загрузки содержимого
    let mut ins = TvIns { parent, after: -0xFFFE, mask: 1 | 2 | 4 | 0x20 | 0x40, h_item: 0, state: 0, smask: 0, text: t.as_ptr(), cch: 0, img: ic, simg: ic, kids: dir as i32, param: idx as isize, pad: [0; 24] };
    tmsg(0x1132, 0, ptr(&mut ins)) // TVM_INSERTITEMW
}
// tree_fill: заполнить узел содержимым папки.
fn tree_fill(parent: isize, d: &std::path::Path) { for (n, p, dir) in dir_items(d) { tree_item(parent, &n, p, dir); } }
// item_param: индекс узла в NODES. node_path: путь файла/папки узла.
// sel_item: выбранный узел.
fn item_param(h: isize) -> usize { let mut it = [0x14isize, h, 0, 0, 0, 0, 0]; tmsg(0x113E, 0, it.as_mut_ptr() as isize); it[6] as usize } // TVM_GETITEMW: TVIF_PARAM | TVIF_HANDLE
fn node_path(h: isize) -> Option<PathBuf> { NODES.lock().unwrap().get(item_param(h)).map(|n| n.0.clone()) }
fn sel_item() -> isize { tmsg(0x110A, 9, 0) } // TVM_GETNEXTITEM, TVGN_CARET
// ===== tree_reset: построить дерево заново =====
// Корень - название корневой папки (или "Jot"). Папка раскрыта.
fn tree_reset() {
    let root = ROOT.get().unwrap();
    tmsg(0x1101, 0, -0x10000); // TVM_DELETEITEM(TVI_ROOT): всё
    NODES.lock().unwrap().clear();
    let r = tree_item(-0x10000, &root.file_name().map_or("Jot".into(), |n| n.to_string_lossy().into_owned()), root.clone(), true);
    NODES.lock().unwrap()[0].1 = true; // до раскрытия: TVN_ITEMEXPANDING не должен грузить второй раз
    tree_fill(r, root);
    tmsg(0x1102, 2, r); // TVM_EXPAND, TVE_EXPAND
}
// ===== tree_search: поиск по заметкам =====
// Ищет текст q (без учёта регистра) в именах и в содержимом всех заметок
// корня и показывает плоский список совпадений ("Найдено: N"). Не больше 500
// результатов (ЧТО МОЖНО МЕНЯТЬ: число 500).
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
// ===== tree_reload: перечитать содержимое папки =====
// Удаляет детей узла и читает папку заново (например, после создания или
// удаления файла).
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
// tree_select: выбрать в дереве узел с указанным путём среди детей узла h.
fn tree_select(h: isize, p: &std::path::Path) {
    let mut c = tmsg(0x110A, 4, h);
    while c != 0 { if node_path(c).as_deref() == Some(p) { tmsg(0x110B, 9, c); return; } c = tmsg(0x110A, 1, c); } // TVGN_NEXT / TVM_SELECTITEM(TVGN_CARET)
}
// ===== tree_draw: подсветка выбранной заметки, когда дерево не в фокусе =====
// Встроенная подсветка в тёмной теме почти не видна, поэтому выбранный узел
// красится слабым цветом на всю строку. Работает через NM_CUSTOMDRAW:
// стадия 1 - просим уведомления по элементам; стадия 0x10001 - для
// выбранного узла заливаем строку и задаём цвет фона текста.
// ЧТО МОЖНО МЕНЯТЬ: число 15 в mix(th(2), 0xFFFFFF, 15) (тёмная) и
// mix(th(2), 0, 15) (светлая) - процент подмешивания светлого/тёмного цвета:
// больше число - заметнее подсветка.
// Смещения полей структуры NMTVCUSTOMDRAW для 64 бит: стадия +24, hdc +32,
// rc +40, элемент +56, состояние +64, цвет фона текста +84.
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
// ===== tree_notify: обработчик уведомлений от дерева папок =====
// ЧТО делает: дерево (окно SysTreeView32 слева) шлёт главному окну "уведомления" (WM_NOTIFY), когда с ним что-то случилось:
// пользователь раскрыл папку, выбрал файл, нажал клавишу, закончил переименование, начал перетаскивание, нажал правую кнопку.
// Эта функция смотрит, какое именно уведомление пришло, и делает нужное действие в Jot.
// ЗАЧЕМ: так дерево связано с остальной программой (открыть заметку, удалить, переименовать, перенести).
// КОГДА вызывается: из оконной процедуры wnd_proc (ветка WM_NOTIFY), когда уведомление пришло именно от дерева.
// Синтаксис Rust: `fn` - объявление функции. `lp: isize` - параметр с именем lp и типом isize (целое число со знаком размером с указатель, 64 бита).
// Здесь lp - это адрес (число) структуры с описанием уведомления, который Windows передал вместе с сообщением.
// Слово "уведомление" ниже: каждое имеет свой числовой код; коды записаны в шестнадцатеричном виде (0x...), знак _ в числах - просто разделитель для чтения.
fn tree_notify(lp: isize) {
    // `let` создаёт переменную (по умолчанию её нельзя менять). `unsafe { ... }` - блок, где мы сами отвечаем за безопасность: компилятор не может проверить, что число lp - это правда адрес.
    // `lp as *const NmTv` - превращаем число в "сырой указатель" на структуру NmTv (описание уведомления дерева). `&*` - берём из указателя обычную ссылку.
    // Итог: n - это структура, из которой читаем код уведомления (n.hdr.code), действие (n.action) и данные узла (n.new).
    let n = unsafe { &*(lp as *const NmTv) };
    // `match` - выбор по значению, как длинный if/else. Ниже перечислены "ветки": код уведомления => что делать.
    // Запись `КОД if условие =>` значит "эта ветка сработает, только если ещё и условие истинно".
    match n.hdr.code {
        // Ветка: TVN_ITEMEXPANDINGW (узел дерева сейчас раскрывается). action == 2 это TVE_EXPAND, то есть именно раскрытие (а не сворачивание).
        // Идея: содержимое папки читается с диска только при первом раскрытии ("ленивая" загрузка), чтобы запуск был быстрым.
        0xFFFF_FE3A if n.action == 2 => { // TVN_ITEMEXPANDINGW, TVE_EXPAND
            // Кортеж (пара) из двух переменных: h - дескриптор (номер-ручка) раскрываемого узла, i - его параметр: индекс записи в списке NODES.
            // `as usize` - превращаем число в беззнаковое целое размером с указатель (так индексы используют для доступа к спискам).
            let (h, i) = (n.new[1], n.new[6] as usize);
            // NODES - общий список (Vec) записей "путь папки, загружена ли она". Mutex - замок: пока мы держим его через .lock(), другой поток не лезет в список. `.unwrap()` - "если ошибка, аварийно остановиться".
            // `v.get_mut(i)` берёт запись номер i (Option: может быть пусто), `.filter(|x| !x.1)` оставляет её, только если папка ещё НЕ загружена (поле .1 = false).
            // `.map(|x| {...})` - замыкание (маленькая безымянная функция): помечаем папку загруженной (x.1 = true) и возвращаем копию её пути (x.0.clone()).
            // Если папка уже была загружена, d будет None (пусто) и ничего не делаем.
            let d = { let mut v = NODES.lock().unwrap(); v.get_mut(i).filter(|x| !x.1).map(|x| { x.1 = true; x.0.clone() }) };
            // `if let Some(d) = ...` - "если значение не пусто, достань его в d". Тогда заполняем узел h содержимым папки d (tree_fill).
            if let Some(d) = d { tree_fill(h, &d); }
        }
        // Ветка: TVN_SELCHANGEDW (выбранный узел изменился). Берём путь выбранного узла из NODES и оставляем его, только если это файл и не включён тихий режим QUIET
        // (QUIET нужен, чтобы программные выделения не открывали файлы). Потом open_file(p) открывает заметку.
        // Если n.action == 1 (TVC_BYMOUSE: выбрали мышью), фокус сразу переходит в редактор RICH, чтобы можно было печатать.
        0xFFFF_FE3D => if let Some(p) = { let v = NODES.lock().unwrap().get(n.new[6] as usize).map(|x| x.0.clone()); v }.filter(|p| p.is_file() && !QUIET.load(Relaxed)) { open_file(p); if n.action == 1 { unsafe { SetFocus(RICH.load(Relaxed)); } } }, // TVN_SELCHANGEDW; выбор мышью (TVC_BYMOUSE) - сразу в редактор
        // Ветка: TVN_KEYDOWN (нажата клавиша в дереве). Код клавиши лежит в структуре со смещением 24 байта от начала (сразу после заголовка), читаем 2 байта (u16).
        // 0x2E - это VK_DELETE (клавиша Delete): удаляем выбранный узел в корзину через delete_sel().
        0xFFFF_FE64 if unsafe { *((lp as *const u8).add(24) as *const u16) } == 0x2E => delete_sel(), // TVN_KEYDOWN, VK_DELETE
        // То же уведомление, клавиша 0x71 = F2: включаем правку подписи узла (сообщение 0x1141 = TVM_EDITLABELW), т.е. переименование на месте.
        0xFFFF_FE64 if unsafe { *((lp as *const u8).add(24) as *const u16) } == 0x71 => { tmsg(0x1141, 0, sel_item()); } // F2: правка подписи
        // Ветка: TVN_ENDLABELEDITW (пользователь закончил править имя в дереве). Структура = заголовок + описание узла; при отмене (Esc) указатель на текст равен нулю.
        0xFFFF_FE34 => { // TVN_ENDLABELEDITW: NMTVDISPINFOW = заголовок + TVITEMW; при отмене pszText = 0
            // it - массив из 7 чисел с описанием узла (TVITEMW); it[1] - дескриптор узла, it[3] - адрес нового текста (UTF-16).
            let it = unsafe { &*((lp as *const isize).add(3) as *const [isize; 7]) };
            // Если текст есть (не отмена): читаем строку из UTF-16 до завершающего нуля (считаем длину циклом) и переводим в обычный String Rust.
            // Затем tree_rename переименовывает файл или папку на диске.
            if it[3] != 0 { let s = unsafe { let q = it[3] as *const u16; String::from_utf16_lossy(std::slice::from_raw_parts(q, (0..).take_while(|&i| *q.add(i) != 0).count())) }; tree_rename(it[1], &s); }
        }
        // Ветка: TVN_BEGINDRAGW (левая кнопка) или TVN_BEGINRDRAGW (правая): начато перетаскивание. Знак | в ветке значит "или".
        // Работает только для файлов. DRAGR запоминает, правой ли кнопкой тащат; DRAGF запоминает перетаскиваемый узел.
        // SetCapture отдаёт мышь главному окну, чтобы оно получало движения мыши и отпускание кнопки даже за пределами дерева.
        0xFFFF_FE38 | 0xFFFF_FE37 => { let h = n.new[1]; if node_path(h).is_some_and(|p| p.is_file()) { DRAGR.store(n.hdr.code == 0xFFFF_FE37, Relaxed); DRAGF.store(h, Relaxed); unsafe { SetCapture(MAIN.load(Relaxed)); } } } // TVN_BEGINDRAGW / TVN_BEGINRDRAGW: мышь забирает главное окно (WM_MOUSEMOVE/WM_LBUTTONUP)
        // Ещё раз TVN_KEYDOWN: если зажат Ctrl (GetKeyState(0x11) < 0; VK_CONTROL = 0x11) и нажата X, C или V (коды 0x58, 0x43, 0x56),
        // то Ctrl+X вырезает файл (tree_copy(true)), Ctrl+C копирует (tree_copy(false)), Ctrl+V вставляет в папку-цель (tree_paste).
        // `matches!` - проверка "значение равно одному из вариантов". `_ =>` в конце ветки = "всё остальное".
        0xFFFF_FE64 if unsafe { GetKeyState(0x11) < 0 && matches!(*((lp as *const u8).add(24) as *const u16), 0x58 | 0x43 | 0x56) } => match unsafe { *((lp as *const u8).add(24) as *const u16) } { 0x58 => tree_copy(true), 0x43 => tree_copy(false), _ => tree_paste(target_dir().1) }, // Ctrl+X / C / V
        // Ветка: NM_RCLICK (правая кнопка мыши на дереве): показываем контекстное меню дерева.
        0xFFFF_FFFB => tree_menu(), // NM_RCLICK
        // `_` - все остальные уведомления: ничего не делаем (пустой блок {}).
        _ => {}
    }
}
// ----- Файлы -----
// ===== open_file: открыть заметку из файла =====
// ЧТО делает: читает файл с диска, кладёт его текст в редактор и подготавливает окно (заголовок, подсветку, прокрутку).
// ЗАЧЕМ: это единственный путь, как заметка попадает в редактор.
// КОГДА вызывается: при выборе файла в дереве, при запуске с файлом в аргументе, при создании/переносе заметки.
// `p: PathBuf` - путь к файлу (PathBuf - владеемая строка-путь).
fn open_file(p: PathBuf) {
    // CUR - глобальная переменная "какой файл открыт сейчас" (Option<PathBuf>: либо путь, либо пусто) под замком Mutex.
    // Если этот файл уже открыт - выходим (`return`), чтобы не перечитывать зря.
    if CUR.lock().unwrap().as_ref() == Some(&p) { return; }
    // --- шаг: сохраняем прежнюю заметку ---
    // send - обёртка Jot над SendMessage для редактора. EM_GETMODIFY спрашивает "текст менялся?"; если не ноль, вызываем save_file() до смены заметки.
    if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); }
    // --- шаг: читаем файл ---
    // std::fs::read читает файл целиком в байты. `unwrap_or_default()` - при ошибке чтения берётся пустое значение (пустой текст), без аварии.
    let txt = std::fs::read(&p).unwrap_or_default();
    // Запоминаем время изменения файла (MTIME, атомарная переменная; Relaxed - самый простой режим доступа к ней). Нужно, чтобы потом заметить правку файла другой программой.
    MTIME.store(mtime(&p), Relaxed);
    // Записываем в CUR путь открытого файла. `*` перед выражением значит "записать значение внутрь".
    *CUR.lock().unwrap() = Some(p);
    send(EM_SETEVENTMASK, 0, 0); // загрузка не должна запускать стилизацию по EN_CHANGE: ниже одна полная
    // Кладём текст в редактор. from_utf8_lossy переводит байты в строку (непонятные байты заменит на знак вопроса), trim_start_matches убирает метку порядка байтов BOM (символ U+FEFF) в начале файла.
    set_editor_text(String::from_utf8_lossy(&txt).trim_start_matches('\u{FEFF}'));
    // Сбрасываем флаг "изменено": только что загруженный текст не считается правкой, и автосохранение не сработает.
    send(EM_SETMODIFY, 0, 0);
    send(0xCD, 0, 0); // EM_EMPTYUNDOBUFFER: Ctrl+Z не заходит в предыдущую заметку
    // Очищаем PREV - запомненное прежнее состояние для подсветки (пустой кортеж: пустые списки и нули), чтобы подсветка новой заметки считалась с нуля.
    *PREV.lock().unwrap() = (vec![], 0, 0, vec![]);
    // Очищаем список свёрнутых разделов: у новой заметки он свой.
    FOLD.lock().unwrap().clear();
    // Ставим курсор в начало: выделение от 0 до 0 (массив из двух чисел i32 передаётся как адрес).
    send(EM_EXSETSEL, 0, [0i32, 0].as_ptr() as isize);
    // Снова включаем уведомления редактора (маска ENM_EVENTS - константа с нужными событиями).
    send(EM_SETEVENTMASK, 0, ENM_EVENTS);
    // Полная перестилизация текста (Markdown-подсветка) для новой заметки.
    restyle(true);
    // Прокручиваем вид в самый верх (позиция 0, 0).
    send(EM_SETSCROLLPOS, 0, [0i32, 0].as_ptr() as isize);
    // Обновляем поле заголовка и заголовок окна (по имени файла).
    set_title(""); title_sync();
    // Если открыт режим поиска, сразу прыгаем к первому совпадению в новой заметке.
    if SEARCH.load(Relaxed) { find_jump(0, true); } // в результатах поиска: сразу к первому совпадению
}
// Новая заметка в выбранной папке (stem None) или заметка за сегодня в корне: имя уникально, файл создаётся пустым, узел папки перечитывается.
// ===== create_note: создать новую заметку =====
// ЧТО делает: создаёт файл .md с шаблоном. daily = false: обычная "Новая заметка" в выбранной папке; daily = true: ежедневная заметка с именем-датой (ГГГГ-ММ-ДД.md).
// ЗАЧЕМ: быстрое создание заметок (Ctrl+N, кнопка панели, меню дерева).
// КОГДА вызывается: из command() (кнопки 2 и 3) и из меню дерева.
// `daily: bool` - параметр "да/нет".
// ЧТО МОЖНО МЕНЯТЬ: имя новой заметки - текст "Новая заметка" ниже; шаблон ежедневной - текст "## Задачи ... ## Заметки ... ## Журнал дня"; названия дней недели - массив day.
fn create_note(daily: bool) {
    // Получаем папку-цель: h - дескриптор её узла в дереве, d - путь папки на диске.
    let (h, d) = target_dir();
    // `mut` - переменная, которую можно менять. t - массив из 8 чисел u16 (SYSTEMTIME: год, месяц, день недели, день, час, минута, секунда, мс).
    // GetLocalTime заполняет его текущим местным временем. `&mut t` - передаём изменяемую ссылку.
    let mut t = [0u16; 8]; unsafe { GetLocalTime(&mut t); }
    // p - путь будущего файла. Ежедневная: папка + "ГГГГ-ММ-ДД.md" (format! подставляет числа, {:04} - минимум 4 цифры с нулями). Обычная: uniq придумывает свободное имя "Новая заметка.md", "Новая заметка 2.md" и т.д.
    let p = if daily { d.join(format!("{:04}-{:02}-{:02}.md", t[0], t[1], t[3])) } else { uniq(&d, "Новая заметка", ".md") }; // ежедневная - одно имя на день
    // Шаблон: заголовок и метка времени; у ежедневной ещё день недели и разделы. Существующая ежедневная только открывается.
    // name - имя файла без расширения (для заголовка). map_or(пусто, ...) - если имени нет, берётся пустая строка.
    let name = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
    // day - название дня недели по номеру t[2] (0 = воскресенье). `% 7` - остаток от деления, защита от выхода за границы массива.
    let day = ["Воскресенье", "Понедельник", "Вторник", "Среда", "Четверг", "Пятница", "Суббота"][t[2] as usize % 7];
    // stamp - строка-цитата Markdown с кодом "Создано: дд.мм.гггг чч:мм" (\n - перевод строки).
    let stamp = format!("> `Создано: {:02}.{:02}.{:04}  {:02}:{:02}`\n", t[3], t[1], t[0], t[4], t[5]); // цитата с кодом
    // head - начало файла: у ежедневной "## имя - день", у обычной "# имя" и метка времени. `{stamp}` в format! подставляет переменную.
    let head = if daily { format!("{stamp}## {name} — {day}\n\n") } else { format!("# {name}\n\n{stamp}\n") };
    // fresh = файла ещё нет (`!` - "не"). Существующая ежедневная заметка только откроется, не перезапишется.
    let fresh = !p.exists();
    // caret - позиция курсора после создания: длина шаблона в единицах UTF-16 (так считает RichEdit).
    let caret = head.encode_utf16().count(); // у ежедневной - пустая строка под разделом дня, у обычной - конец шаблона
    // Если файл новый - записываем его: шаблон head, а у ежедневной ещё разделы. При ошибке записи (is_err) показываем окно ошибки и выходим.
    if fresh && std::fs::write(&p, head + if daily { "\n\n## Задачи\n- [ ] \n\n## Заметки\n- \n\n## Журнал дня\n- \n" } else { "" }).is_err() { return error_box("Не удалось создать заметку."); }
    // Если создали новый файл, перечитываем папку в дереве, чтобы он там появился.
    if fresh { tree_reload(h); }
    // Выделяем файл в дереве (это заодно открывает его через open_file).
    tree_select(h, &p);
    // Для нового файла ставим курсор на позицию caret.
    if fresh { set_sel(caret, caret); }
    // SetFocus - отдать клавиатурный фокус окну редактора, чтобы сразу печатать.
    unsafe { SetFocus(RICH.load(Relaxed)); }
}
// Удаление в корзину (с возможностью вернуть): свой вопрос, затем SHFileOperationW FO_DELETE + FOF_ALLOWUNDO | FOF_NOCONFIRMATION. true - удалено.
// ===== recycle: удалить в корзину =====
// ЧТО делает: спрашивает подтверждение и отправляет файл или папку (и вложения extra) в корзину Windows, откуда можно восстановить. Возвращает true, если удалено.
// КОГДА вызывается: из delete_sel().
// `&Path` и `&[PathBuf]` - ссылки (заимствование без копирования): путь и срез (часть списка) путей. `-> bool` - функция возвращает да/нет.
// ЧТО МОЖНО МЕНЯТЬ: текст вопроса "Удалить «...» в корзину?".
fn recycle(p: &Path, extra: &[PathBuf]) -> bool {
    // Собираем текст вопроса; если есть вложения, добавляем "Вместе с вложениями: число".
    let q = format!("Удалить «{}» в корзину?{}", p.file_name().unwrap_or_default().to_string_lossy(), if extra.is_empty() { String::new() } else { format!("\nВместе с вложениями: {}", extra.len()) });
    // Показываем окно Да/Нет. 0x24 = MB_YESNO | MB_ICONQUESTION. Результат 6 = IDYES (Да); иначе выходим с false. w(...) переводит строку Rust в UTF-16 для WinAPI.
    if unsafe { MessageBoxW(MAIN.load(Relaxed), w(&q).as_ptr(), w("Jot").as_ptr(), 0x24) } != 6 { return false; } // MB_YESNO | MB_ICONQUESTION, IDYES
    // from - список путей в формате WinAPI: UTF-16 числа, каждый путь заканчивается нулём. `Vec` - растущий список, `vec![]` - пустой.
    let mut from: Vec<u16> = vec![];
    // Цикл `for`: перебираем сам файл p и затем все вложения; каждый путь дописываем в from и ставим нулевой разделитель.
    for f in std::iter::once(p).chain(extra.iter().map(|e| e.as_path())) { from.extend(f.to_string_lossy().encode_utf16()); from.push(0); } // список путей: каждый с нулём, в конце второй
    // Второй ноль в конце: так WinAPI понимает, что список закончился.
    from.push(0);
    // op - структура-заказ для SHFileOperationW: func 3 = FO_DELETE (удалить), flags 0x50 = FOF_ALLOWUNDO (в корзину) | FOF_NOCONFIRMATION (без собственного вопроса Windows).
    // `null()` - пустой указатель (значения нет).
    let mut op = ShFileOp { hwnd: MAIN.load(Relaxed), func: 3, from: from.as_ptr(), to: null(), flags: 0x50, aborted: 0, map: 0, title: null() };
    // Выполняем операцию. r == 0 значит успех.
    let r = unsafe { SHFileOperationW(&mut op) };
    // Последнее выражение без `;` - это значение, которое возвращает функция: успех и не отменено пользователем.
    r == 0 && op.aborted == 0
}
// ===== delete_sel: удалить выбранное в дереве =====
// ЧТО делает: отправляет выбранную папку или заметку (вместе с её вложениями) в корзину и очищает редактор, если открытая заметка удалена.
// КОГДА вызывается: клавиша Del в дереве, кнопка панели (команда 4), пункт меню "Удалить".
fn delete_sel() {
    // h - дескриптор выбранного узла дерева (0, если ничего не выбрано).
    let h = sel_item();
    // `let Some(p) = ... else { return };` - достать значение или выйти из функции. Нет выбора, нет пути или это корень - выходим (корневую папку удалять нельзя).
    let Some(p) = (h != 0).then(|| node_path(h)).flatten().filter(|p| Some(p) != ROOT.get()) else { return };
    // ex - список вложений заметки, которые уйдут вместе с ней (для папки пустой список).
    let ex = if p.is_file() { note_atts(&p) } else { vec![] };
    // Если пользователь не подтвердил или удаление не удалось, выходим.
    if !recycle(&p, &ex) { return; }
    // Если удалён файл (у пути есть расширение), пробуем убрать опустевшую папку вложений рядом. remove_dir удаляет только пустую папку; `let _ =` - результат намеренно игнорируем.
    if let Some(d) = p.parent().filter(|_| p.extension().is_some()) { let _ = std::fs::remove_dir(d.join(ATT)); } // пустая папка вложений не остаётся
    // Сбрасываем кэш картинок в заметках (они могли ссылаться на удалённые файлы).
    img_clear();
    // tmsg - обёртка над SendMessage для дерева. 0x1101 = TVM_DELETEITEM: убрать узел h из дерева.
    tmsg(0x1101, 0, h);
    // Если открытая заметка была удалена (лежит внутри удалённого пути), то ниже очищаем редактор.
    if CUR.lock().unwrap().as_ref().is_some_and(|c| c.starts_with(&p)) {
        // Помечаем, что открытой заметки нет (None).
        *CUR.lock().unwrap() = None;
        // Выключаем события, очищаем текст, сбрасываем флаг изменения, включаем события обратно.
        send(EM_SETEVENTMASK, 0, 0); set_editor_text(""); send(EM_SETMODIFY, 0, 0); send(EM_SETEVENTMASK, 0, ENM_EVENTS);
        // Сброс запомненного состояния подсветки (как в open_file).
        *PREV.lock().unwrap() = (vec![], 0, 0, vec![]);
        // Перестилизация, обновление заголовков.
        restyle(true); set_title(""); title_sync();
    }
}
// Узел-цель создания: выделенная папка, у выделенного файла - его папка (и обычная, и ежедневная заметки создаются там же).
// ===== target_dir: куда создавать новое =====
// ЧТО делает: возвращает пару (узел дерева, путь папки), куда класть новую заметку или папку. Если выделена папка - она; если выделен файл - его папка; иначе корень.
// `-> (isize, PathBuf)` - функция возвращает пару значений.
fn target_dir() -> (isize, PathBuf) {
    // Корневая папка заметок. ROOT - глобальная "записать один раз" ячейка; .get() достаёт значение.
    let root = ROOT.get().unwrap();
    // По умолчанию цель - корень. 0x110A = TVM_GETNEXTITEM, параметр 0 = TVGN_ROOT (корневой узел).
    let (mut h, mut d) = (tmsg(0x110A, 0, 0), root.clone()); // TVGN_ROOT
    // s - выделенный узел.
    let s = sel_item();
    // Если выделен узел и у него есть путь: папка - берём её; файл - берём родительский узел (TVGN_PARENT = 3) и родительскую папку.
    if let Some(p) = (s != 0).then(|| node_path(s)).flatten() { if p.is_dir() { (h, d) = (s, p); } else { (h, d) = (tmsg(0x110A, 3, s), p.parent().unwrap_or(root).to_path_buf()); } } // TVGN_PARENT
    // Возвращаем пару.
    (h, d)
}
// ===== new_folder: создать новую папку =====
// ЧТО делает: создаёт папку "Новая папка" в выбранном месте и сразу включает ввод имени.
// КОГДА вызывается: команда меню дерева "Новая папка здесь".
// ЧТО МОЖНО МЕНЯТЬ: имя по умолчанию - текст "Новая папка".
fn new_folder() {
    let (h, d) = target_dir();
    // Придумываем свободное имя папки (без расширения).
    let p = uniq(&d, "Новая папка", "");
    // Создаём папку на диске; если не вышло, показываем ошибку и выходим.
    if std::fs::create_dir(&p).is_err() { return error_box("Не удалось создать папку."); }
    // Перечитываем родительский узел и выделяем новую папку.
    tree_reload(h);
    tree_select(h, &p);
    // Фокус на дерево, чтобы правка имени работала.
    unsafe { SetFocus(TREE.load(Relaxed)); }
    tmsg(0x1141, 0, sel_item()); // TVM_EDITLABELW: имя папки сразу вводится на месте
}
// Переименование узла по окончании правки подписи: у файла расширение сохраняется; открытая заметка переезжает на новый путь, у загруженной папки перечитываются дети.
// ===== tree_rename: переименовать файл или папку =====
// ЧТО делает: после правки подписи в дереве переименовывает объект на диске, обновляет ссылки и пути.
// КОГДА вызывается: из tree_notify (TVN_ENDLABELEDITW). h - узел, name - новый текст (&str - ссылка на строку).
fn tree_rename(h: isize, name: &str) {
    // old - прежний путь. Корень переименовывать нельзя.
    let Some(old) = node_path(h).filter(|p| Some(p) != ROOT.get()) else { return };
    // Чистим имя от запрещённых в Windows символов (новая переменная name скрывает прежнюю - в Rust это называется shadowing).
    let name = clean_name(name);
    // new - новый путь: у папки просто имя, у файла имя плюс прежнее расширение.
    let new = old.with_file_name(if old.is_dir() { name.to_string() } else { format!("{name}.{}", old.extension().unwrap_or_default().to_string_lossy()) });
    // Ничего не делаем, если имя пустое, не изменилось или уже занято другим файлом (сравнение без учёта регистра, как в Windows).
    if name.is_empty() || new == old || new.exists() && new.to_string_lossy().to_lowercase() != old.to_string_lossy().to_lowercase() { return; }
    // Сохраняем несохранённый текст до переименования.
    if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); }
    // Переименование на диске; при ошибке выходим.
    if std::fs::rename(&old, &new).is_err() { return; }
    // Копия пути открытой заметки.
    let cur = CUR.lock().unwrap().clone();
    // Если открытая заметка лежит внутри переименованного объекта, подменяем её путь на новый.
    if let Some(r) = cur.as_ref().and_then(|c| c.strip_prefix(&old).ok()) { *CUR.lock().unwrap() = Some(if r.as_os_str().is_empty() { new.clone() } else { new.join(r) }); }
    // Для файла правим в тексте других заметок ссылки на старое имя (relink).
    if new.is_file() { relink(&old, &new); }
    // Обновляем запись в NODES (новый путь) и узнаём, была ли папка загружена.
    let loaded = NODES.lock().unwrap().get_mut(item_param(h)).map_or(false, |n| { n.0 = new.clone(); n.1 });
    // Новое имя в формате UTF-16.
    let t = w(&name);
    // 0x113F = TVM_SETITEMW: меняем текст узла. Маска 0x11 = TVIF_TEXT | TVIF_HANDLE.
    tmsg(0x113F, 0, [0x11isize, h, 0, t.as_ptr() as isize, 0, 0, 0].as_ptr() as isize); // TVM_SETITEMW: TVIF_TEXT | TVIF_HANDLE
    // Если это загруженная папка, перечитываем детей (пути изменились).
    if loaded && new.is_dir() { tree_reload(h); }
    // Обновляем заголовки.
    title_sync();
    set_title("");
}
// ----- Перенос и копирование заметок вместе с вложениями -----
// Вложения заметки лежат в "вложенные файлы" рядом с ней и вставлены ссылками ![[имя]] / ![](путь/имя); привязка по имени файла (как в img_find), поэтому перенос = те же имена в папке "вложенные файлы" новой папки.
// ===== DRAGR, DRAGF, CLIPF: состояние перетаскивания и буфера дерева =====
// `static` - глобальная переменная на всю программу. AtomicBool / AtomicIsize - числа/флаги, безопасные для доступа из разных мест (читаются через .load, пишутся через .store).
// DRAGR: тащат правой кнопкой? DRAGF: какой узел-файл тащат (0 = ничего). CLIPF: буфер дерева (Ctrl+X / Ctrl+C): путь файла и флаг "вырезан".
// `Mutex<Option<...>>` - значение, которое может отсутствовать, под замком.
static DRAGR: AtomicBool = AtomicBool::new(false); // перетаскивание правой кнопкой: при отпускании - меню "Переместить / Копировать"
static DRAGF: AtomicIsize = AtomicIsize::new(0); // перетаскиваемый узел-файл (0 - перетаскивания нет)
static CLIPF: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None); // буфер дерева: файл и "вырезан?"
// ===== ask: вопрос Да/Нет =====
// Показывает окно с вопросом q и возвращает true, если нажато "Да" (6 = IDYES). Заголовок окна - "Jot".
fn ask(q: &str) -> bool { unsafe { MessageBoxW(MAIN.load(Relaxed), w(q).as_ptr(), w("Jot").as_ptr(), 0x24) == 6 } } // MB_YESNO | MB_ICONQUESTION, IDYES
// Вхождения имени файла n в тексте: как есть и с "%20" вместо пробелов (стандартная запись ссылки в Markdown и Obsidian); перед именем - разделитель ссылки (/ [ ( < | " ' =),
// после - её конец (] ) | > " ' # или пробел перед подписью). Разбор по вхождениям, а не по синтаксису: ловит ![[имя]], ![](путь/имя), <путь с пробелами>, пробелы без экранирования и <img src>.
// ===== name_spans: найти упоминания файла в тексте =====
// ЧТО делает: ищет в тексте заметки все места, где встречается имя файла n (и его вариант с %20 вместо пробелов), и возвращает список (начало, конец, на что заменить).
// ЗАЧЕМ: при переносе или переименовании нужно найти и поправить ссылки на вложения.
// КОГДА вызывается: att_refs, retarget. `Vec<(usize, usize, String)>` - список троек.
fn name_spans(txt: &str, n: &str, to: &str) -> Vec<(usize, usize, String)> {
    // vs - варианты имени: (что искать, чем заменять).
    let mut vs = vec![(n.to_string(), to.to_string())];
    // Если в имени есть пробелы, добавляем вариант с %20.
    if n.contains(' ') { vs.push((n.replace(' ', "%20"), to.replace(' ', "%20"))); }
    let mut v = vec![];
    // Перебираем варианты; для каждого ищем все вхождения (match_indices).
    for (a, b) in vs {
        for (i, _) in txt.match_indices(&a) {
            // p - символ перед вхождением, q - символ после. Нужно, чтобы не принять кусок длинного имени за ссылку.
            let (p, q) = (txt[..i].chars().next_back(), txt[i + a.len()..].chars().next());
            // Вхождение считается ссылкой, если перед ним разделитель (/ [ ( < | " ' = или перевод строки), а после - конец ссылки (] ) | > " ' # пробел). Подходит - добавляем в список v.
            if !a.is_empty() && p.is_none_or(|c| "/\\[(<|\"'=\n\r".contains(c)) && q.is_none_or(|c| "])|>\"'# \n\r".contains(c)) { v.push((i, i + a.len(), b.clone())); }
        }
    }
    // Возвращаем результат.
    v
}
// Имена вложений заметки: файлы папки вложений att, упомянутые в тексте.
// ===== att_refs: какие вложения упомянуты в заметке =====
// Берёт файлы из папки вложений att и оставляет только те, чьё имя встречается в тексте. Возвращает их имена.
// `.into_iter().flatten().flatten()` - способ пропустить ошибки чтения папки; дальше цепочка фильтров (filter) и преобразований (map).
fn att_refs(txt: &str, att: &Path) -> Vec<String> {
    std::fs::read_dir(att).into_iter().flatten().flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| !name_spans(txt, n, "").is_empty()).collect()
}
// Ссылки на вложения с переименованными файлами (старое имя -> новое): все вхождения заменяются за один проход (цепочки "a -> a 2 -> a 2 2" невозможны); путь перед именем и "|размер" сохраняются.
// ===== retarget: переписать ссылки =====
// Меняет в тексте старые имена вложений на новые (список map: старое, новое) и возвращает новый текст. Нужно, когда при копировании имя файла получило номер.
fn retarget(txt: &str, map: &[(String, String)]) -> String {
    // sp - все найденные места замены от всех имён.
    let mut sp: Vec<_> = map.iter().flat_map(|(o, n)| name_spans(txt, o, n)).collect();
    // Сортируем по позиции в тексте.
    sp.sort();
    // out - собираемый результат, at - позиция, до которой текст уже скопирован.
    let (mut out, mut at) = (String::new(), 0);
    // Идём по местам: копируем кусок текста до места, затем вставляем замену r. Если места пересеклись (a < at), пропускаем.
    for (a, b, r) in sp { if a >= at { out += &txt[at..a]; out += &r; at = b; } }
    // Дописываем остаток текста и возвращаем результат.
    out + &txt[at..]
}
// Вложения, на которые ссылаются другие заметки той же папки (кроме src): их нельзя ни увозить, ни удалять вместе с заметкой.
// ===== att_shared: вложения, общие с соседями =====
// Возвращает имена вложений, на которые ссылаются другие заметки той же папки (кроме src). Такие файлы нельзя ни увозить, ни удалять вместе с одной заметкой.
fn att_shared(sd: &Path, src: &Path) -> Vec<String> {
    // sa - путь папки вложений рядом с заметками (имя задаёт константа ATT).
    let sa = sd.join(ATT);
    std::fs::read_dir(sd).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != src && p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("txt"))).flat_map(|p| att_refs(&std::fs::read_to_string(&p).unwrap_or_default(), &sa)).collect()
}
// Вложения заметки p, которые уйдут вместе с ней при удалении (общие с соседними заметками остаются).
// ===== note_atts: вложения, уходящие вместе с заметкой =====
// Вложения заметки p, не общие с другими заметками. Используется при удалении (они идут в корзину вместе с заметкой).
fn note_atts(p: &Path) -> Vec<PathBuf> {
    // sd - папка, где лежит заметка.
    let Some(sd) = p.parent() else { return vec![] };
    // sa - папка вложений, txt - текст заметки.
    let (sa, txt) = (sd.join(ATT), String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned());
    // Список общих вложений.
    let shared = att_shared(sd, p);
    // Результат: упомянутые вложения без общих, как полные пути.
    att_refs(&txt, &sa).into_iter().filter(|n| !shared.iter().any(|x| x.eq_ignore_ascii_case(n))).map(|n| sa.join(n)).collect()
}
// Одна заметка в папку to_dir. mv: перенос (занятое имя - подтверждение замены), иначе копия (занятое имя - подтверждение и "имя 2"). Вложения едут следом;
// у занятого имени вложения оно получает инкремент, а ссылки в тексте правятся. При переносе вложение, нужное соседним заметкам старой папки, не удаляется оттуда, а копируется.
// ===== transfer: перенести или скопировать одну заметку =====
// ЧТО делает: переносит (mv = true) или копирует заметку в папку to_dir вместе с вложениями; при занятом имени спрашивает; ссылки в тексте правит.
// Возвращает Some(новый путь) или None, если отказались/не вышло (`Option<PathBuf>`: значение либо пусто). Знак `?` после выражения: если там пусто или ошибка, функция сразу возвращает None.
fn transfer(src: &Path, to_dir: &Path, mv: bool) -> Option<PathBuf> {
    // sd - исходная папка, name - имя файла.
    let (sd, name) = (src.parent()?.to_path_buf(), src.file_name()?.to_string_lossy().into_owned());
    // Перенос в ту же папку бессмыслен - выходим.
    if mv && sd == to_dir { return None; }
    // Сначала сохраняем открытую заметку.
    if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); } // на диске должен лежать актуальный текст
    // dest - путь назначения.
    let mut dest = to_dir.join(&name);
    // Если имя занято: при переносе спрашиваем про замену, при копии - про создание копии под новым именем (uniq).
    if dest.exists() {
        if mv { if !ask(&format!("В папке уже есть «{name}». Заменить?")) { return None; } }
        else {
            if !ask(&format!("В папке уже есть «{name}». Создать копию?")) { return None; }
            dest = uniq(to_dir, &src.file_stem()?.to_string_lossy(), &src.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy())));
        }
    }
    // fail - замыкание (маленькая функция): показывает ошибку и возвращает None.
    let fail = || { error_box("Не удалось выполнить операцию."); None };
    // raw - байты исходного файла; txt - его текст.
    let raw = std::fs::read(src).ok()?;
    let txt = String::from_utf8_lossy(&raw).into_owned();
    // sa - папка вложений источника, da - назначения.
    let (sa, da) = (sd.join(ATT), to_dir.join(ATT));
    // Упомянутые в заметке вложения.
    let names = att_refs(&txt, &sa);
    // map - список переименований вложений (старое, новое).
    let mut map = vec![];
    // Если вложения есть: создаём папку вложений в назначении.
    if !names.is_empty() {
        if std::fs::create_dir_all(&da).is_err() { return fail(); }
        // При переносе узнаём общие вложения: их нельзя увозить, их только копируем.
        let shared = if mv { att_shared(&sd, src) } else { vec![] };
        // Для каждого вложения: определяем целевое имя (если занято - уникальное).
        for n in &names {
            let (from, p) = (sa.join(n), Path::new(n));
            let to = if da.join(n).exists() { uniq(&da, &p.file_stem().unwrap_or_default().to_string_lossy(), &p.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()))) } else { da.join(n) };
            // keep = оставить оригинал (копирование или общий файл).
            let keep = !mv || shared.iter().any(|x| x.eq_ignore_ascii_case(n));
            // Копируем файл; если надо - удаляем оригинал.
            let ok = std::fs::copy(&from, &to).is_ok() && (keep || std::fs::remove_file(&from).is_ok());
            // Ошибка - прерываем.
            if !ok { return fail(); }
            // Если имя изменилось, запоминаем в map.
            let nn = to.file_name()?.to_string_lossy().into_owned();
            if nn != *n { map.push((n.clone(), nn)); }
        }
    }
    // Итоговые байты: прежние или с исправленными ссылками.
    let out = if map.is_empty() { raw } else { retarget(&txt, &map).into_bytes() };
    // write_atomic записывает файл надёжно (без риска получить половину файла).
    let done = write_atomic(&dest, &out).is_ok();
    // При ошибке записи или удаления оригинала - сообщаем об ошибке.
    if !done || mv && std::fs::remove_file(src).is_err() { return fail(); }
    // При переносе пробуем убрать опустевшую папку вложений.
    if mv { let _ = std::fs::remove_dir(&sa); } // пустая папка вложений не остаётся (непустая не удаляется)
    // Успех: возвращаем новый путь.
    Some(dest)
}
// transfer + обновление дерева: перечитываются затронутые папки, новый файл выбирается (и открывается); открытая заметка, которую заменили или перенесли, перечитывается с диска.
// ===== tree_transfer: перенос/копия и обновление дерева =====
// Вызывает transfer, затем перечитывает затронутые папки в дереве, выделяет новый файл и открывает его.
fn tree_transfer(src: PathBuf, to: PathBuf, mv: bool) {
    // Если перенос не состоялся - выходим.
    let Some(dest) = transfer(&src, &to, mv) else { return };
    // Если открытая заметка - это источник или назначение, сбрасываем CUR, чтобы файл открылся заново.
    if CUR.lock().unwrap().as_ref().is_some_and(|c| *c == src || *c == dest) { *CUR.lock().unwrap() = None; }
    // root - корневой узел дерева, rp - корневая папка.
    let (root, rp) = (tmsg(0x110A, 0, 0), ROOT.get().unwrap());
    // Перебираем затронутые папки (при переносе - откуда и куда).
    for d in if mv { vec![src.parent().unwrap_or(rp).to_path_buf(), to] } else { vec![to] } {
        // Находим узел папки в дереве.
        let h = if d == *rp { root } else { find_item(root, &d) };
        // Если узел найден, перечитываем.
        if h != 0 { tree_reload(h); }
    }
    // Находим узел нового файла.
    let h = find_item(root, &dest);
    // 0x110B = TVM_SELECTITEM, 9 = TVGN_CARET: выделяем узел.
    if h != 0 { tmsg(0x110B, 9, h); }
    // Если ничего не открыто, открываем перенесённый файл.
    if CUR.lock().unwrap().is_none() { open_file(dest); }
    title_sync();
}
// Вставка из буфера дерева в папку dir: вырезанное переносится (буфер очищается), скопированное копируется.
// ===== tree_paste: вставка из буфера дерева =====
// Вставляет файл из CLIPF в папку dir: вырезанное переносится (буфер очищается), скопированное копируется.
fn tree_paste(dir: PathBuf) {
    // Копия содержимого буфера.
    let c = CLIPF.lock().unwrap().clone();
    // Если буфер пуст - выходим. p - путь, cut - "вырезан".
    let Some((p, cut)) = c else { return };
    // Файл исчез - очищаем буфер.
    if !p.is_file() { *CLIPF.lock().unwrap() = None; return; }
    // Вырезанное вставляется один раз.
    if cut { *CLIPF.lock().unwrap() = None; }
    // Выполняем перенос или копию.
    tree_transfer(p, dir, cut);
}
// ===== tree_copy: положить выбранный файл в буфер дерева =====
// Если выбран файл, записываем его в CLIPF с флагом cut (true - вырезать, false - копировать).
fn tree_copy(cut: bool) { if let Some(p) = node_path(sel_item()).filter(|p| p.is_file()) { *CLIPF.lock().unwrap() = Some((p, cut)); } }
// Перетаскивание файла на папку: цель под курсором подсвечивается (TVGN_DROPHILITE = 8), отпускание кнопки переносит файл.
// ===== drag_target: папка под курсором при перетаскивании =====
// Возвращает узел-папку под курсором мыши или 0. Если это не папка, цели нет.
fn drag_target() -> isize {
    // c - координаты курсора, t - окно дерева.
    let (mut c, t) = ([0i32; 2], TREE.load(Relaxed));
    // GetCursorPos - координаты курсора на экране; ScreenToClient переводит их в координаты окна дерева.
    unsafe { GetCursorPos(&mut c); ScreenToClient(t, &mut c); }
    // 0x1111 = TVM_HITTEST: узнаём, какой узел под точкой. Структура: X и Y упакованы в одно число (Y сдвинут на 32 бита влево), плюс два нуля.
    let it = tmsg(0x1111, 0, [(c[1] as isize) << 32 | c[0] as u32 as isize, 0, 0].as_mut_ptr() as isize); // TVM_HITTEST
    // Если под курсором папка, возвращаем её узел, иначе 0.
    if it != 0 && node_path(it).is_some_and(|p| p.is_dir()) { it } else { 0 }
}
// ===== drag_hover: подсветка цели при движении мыши =====
// Вызывается при движении мыши во время перетаскивания: подсвечивает папку-цель (TVGN_DROPHILITE = 8), если она изменилась.
fn drag_hover() { let it = drag_target(); if tmsg(0x110A, 8, 0) != it { tmsg(0x110B, 8, it); } }
// ===== drag_drop: файл отпущен над деревом =====
// Завершает перетаскивание: ЛКМ - перемещает сразу; ПКМ - показывает меню "Переместить сюда / Копировать сюда / Отмена". Вызывается при отпускании кнопки мыши.
// ЧТО МОЖНО МЕНЯТЬ: тексты пунктов меню в массиве ниже.
fn drag_drop() {
    // src - перетаскиваемый узел (и заодно сбрасываем DRAGF в 0); it - папка-цель.
    let (src, it) = (DRAGF.swap(0, Relaxed), drag_target());
    // Возвращаем мышь (отпускаем захват).
    unsafe { ReleaseCapture(); }
    // mv - решение: Some(true) переместить, Some(false) копировать, None отмена. Для ПКМ показываем меню, иначе сразу "переместить".
    let mv = if DRAGR.load(Relaxed) && it != 0 { unsafe { // как в Проводнике: правая кнопка - меню выбора действия, подсветка папки остаётся на время меню
        // mn - всплывающее меню (CreatePopupMenu), c - координаты курсора.
        let (mn, mut c) = (CreatePopupMenu(), [0i32; 2]);
        // Добавляем пункты: id - номер команды, tx - текст; id 0 - разделитель (флаг 0x800 = MF_SEPARATOR).
        for (id, tx) in [(1, "Переместить сюда"), (2, "Копировать сюда"), (0, ""), (3, "Отмена")] { AppendMenuW(mn, if id == 0 { 0x800 } else { 0 }, id, w(tx).as_ptr()); }
        GetCursorPos(&mut c);
        // TrackPopupMenu показывает меню и ждёт выбора; 0x102 = TPM_RETURNCMD | TPM_RIGHTBUTTON; результат - id пункта.
        let r = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, MAIN.load(Relaxed), null());
        // Удаляем меню из памяти.
        DestroyMenu(mn);
        // Преобразуем выбор в решение: 1 - переместить, 2 - копировать, остальное - отмена.
        match r { 1 => Some(true), 2 => Some(false), _ => None }
    } } else { Some(true) };
    // Снимаем подсветку цели (TVGN_DROPHILITE).
    tmsg(0x110B, 8, 0);
    // Если есть решение, источник и цель-папка, а источник - файл, запускаем tree_transfer.
    if let (Some(mv), Some(s), Some(d)) = (mv, node_path(src), (it != 0).then(|| node_path(it)).flatten()) { if s.is_file() { tree_transfer(s, d, mv); } }
}
// Меню дерева по ПКМ: узел под курсором выделяется, как в Проводнике; пункты без цели (корень) недоступны.
// ===== tree_menu: контекстное меню дерева (ПКМ) =====
// ЧТО делает: выделяет узел под курсором (как в Проводнике), строит и показывает меню и выполняет выбранный пункт.
// КОГДА вызывается: уведомление NM_RCLICK из tree_notify.
// ЧТО МОЖНО МЕНЯТЬ: тексты пунктов и их порядок - массив items (числа 1..9 - номера команд, 0 - разделитель, третье поле - доступен ли пункт); действия - в match ниже.
fn tree_menu() {
    // c - курсор на экране, t - окно дерева.
    let (mut c, t) = ([0i32; 2], TREE.load(Relaxed));
    // Читаем позицию курсора.
    unsafe { GetCursorPos(&mut c); }
    // p - копия позиции; ниже переводим её в координаты дерева.
    let mut p = c;
    unsafe { ScreenToClient(t, &mut p); }
    // ht - структура TVHITTESTINFO: точка, флаги, узел.
    let mut ht = [(p[1] as isize) << 32 | p[0] as u32 as isize, 0, 0]; // TVHITTESTINFO: POINT, flags, hItem
    // Какой узел под курсором.
    let it = tmsg(0x1111, 0, ht.as_mut_ptr() as isize); // TVM_HITTEST
    // Выделяем его.
    if it != 0 { tmsg(0x110B, 9, it); }
    // s - выбранный узел.
    let s = sel_item();
    // Путь узла или None.
    let path = (s != 0).then(|| node_path(s)).flatten();
    // tgt - можно ли действовать с узлом (он есть и это не корень).
    let tgt = path.as_ref().is_some_and(|p| Some(p) != ROOT.get());
    // file - выбран файл?
    let file = path.as_ref().is_some_and(|p| p.is_file());
    // Пункты меню: (номер, текст, доступно ли). Недоступные показываются серыми.
    let items = [(1, "Новая заметка здесь", true), (2, "Новая папка здесь", true), (0, "", true), (7, "Вырезать", file), (8, "Копировать", file), (9, "Вставить", CLIPF.lock().unwrap().is_some()), (0, "", true), (3, "Переименовать (F2)", tgt), (4, "Удалить", tgt), (0, "", true), (5, "Показать в Проводнике", path.is_some()), (6, "Обновить дерево", true)];
    // Далее блок unsafe: создаём меню и показываем.
    unsafe {
        // Новое пустое меню.
        let mn = CreatePopupMenu();
        // Добавляем пункты: 0x800 = разделитель, 1 = MF_GRAYED (серый), 0 = обычный.
        for (id, tx, on) in items { AppendMenuW(mn, if id == 0 { 0x800 } else if on { 0 } else { 1 }, id, w(tx).as_ptr()); } // MF_SEPARATOR / MF_GRAYED
        // Показываем меню в точке курсора и получаем номер выбранного пункта.
        let r = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, MAIN.load(Relaxed), null());
        // Убираем меню.
        DestroyMenu(mn);
        // Выполняем действие по номеру пункта.
        match r {
            // 1: новая заметка.
            1 => create_note(false),
            // 2: новая папка.
            2 => new_folder(),
            // 3: переименовать (фокус на дерево и правка подписи).
            3 => { SetFocus(t); tmsg(0x1141, 0, s); }
            // 4: удалить.
            4 => delete_sel(),
            // 5: показать в Проводнике: открываем explorer.exe с параметром /select, чтобы файл был выделен (для папки - просто открыть её).
            5 => if let Some(p) = path { let a = if p.is_dir() { format!("\"{}\"", p.display()) } else { format!("/select,\"{}\"", p.display()) }; ShellExecuteW(0, w("open").as_ptr(), w("explorer.exe").as_ptr(), w(&a).as_ptr(), null(), 1); },
            // 7: вырезать, 8: копировать.
            7 | 8 => tree_copy(r == 7),
            // 9: вставить в папку-цель.
            9 => tree_paste(target_dir().1),
            // 6: обновить дерево: перестроить и снова выделить открытую заметку.
            6 => { tree_reset(); let cur = CUR.lock().unwrap().clone(); if let Some(p) = cur { tree_select(tmsg(0x110A, 0, 0), &p); } } // замок отпущен до tree_select: тот может вызвать open_file
            // Отмена - ничего не делаем.
            _ => {}
        }
    }
}
// ----- Команды панели и горячих клавиш -----
// ===== sel_range и set_sel: работа с выделением в редакторе =====
// sel_range возвращает (начало, конец) выделения как два неотрицательных числа в правильном порядке (меньшее первым). set_sel(a, b) выделяет диапазон от a до b (a == b - просто ставит курсор).
// EM_EXSETSEL - сообщение редактору "задать выделение". `usize` - беззнаковое целое, `i32` - 32-битное со знаком.
fn sel_range() -> (usize, usize) { let s = sel(); (s[0].min(s[1]).max(0) as usize, s[0].max(s[1]).max(0) as usize) }
fn set_sel(a: usize, b: usize) { send(EM_EXSETSEL, 0, [a as i32, b as i32].as_ptr() as isize); }
// Разметка вокруг выделения: повторное нажатие на уже обёрнутом тексте снимает маркеры; без выделения ставит пару и каретку между ними.
// ===== wrap_sel: обернуть выделение разметкой =====
// ЧТО делает: ставит вокруг выделенного текста маркеры Markdown a и b (например ** и **). Если текст уже обёрнут - снимает маркеры.
// КОГДА вызывается: кнопки панели и Ctrl+B / I / U (см. command, команды 8-13).
fn wrap_sel(a: &str, b: &str) {
    // lo, hi - границы выделения; t - весь текст редактора (список чисел UTF-16).
    let ((lo, hi), t) = (sel_range(), get_editor_text());
    // Маркеры в UTF-16, чтобы сравнивать с текстом редактора.
    let (a16, b16): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
    // al, bl - длины маркеров; hi ограничиваем длиной текста.
    let (al, bl, hi) = (a16.len(), b16.len(), hi.min(t.len()));
    // inner - выделенный текст как строка.
    let inner = String::from_utf16_lossy(&t[lo..hi]);
    // Если сразу перед выделением стоит a и сразу после - b, значит текст уже обёрнут:
    if lo >= al && hi + bl <= t.len() && t[lo - al..lo] == a16[..] && t[hi..hi + bl] == b16[..] {
        // расширяем выделение на маркеры, вставляем вместо них просто inner и выделяем текст заново (маркеры исчезли).
        set_sel(lo - al, hi + bl);
        insert(&inner);
        set_sel(lo - al, hi - al);
    // Иначе вставляем a + текст + b и выделяем исходный текст внутри маркеров.
    } else { insert(&format!("{a}{inner}{b}")); set_sel(lo + al, hi + al); }
}
// Ссылка: выделенный текст становится названием, адрес берётся из буфера, если там один http(s)-адрес.
// ===== link_cmd: вставить ссылку (Ctrl+K) =====
// ЧТО делает: превращает выделение в [название](адрес). Адрес берётся из буфера обмена, если там один http(s)-адрес без пробелов; иначе скобки пустые, курсор внутри них.
fn link_cmd() {
    // Выделение и текст.
    let ((lo, hi), t) = (sel_range(), get_editor_text());
    // clip_u16(13) читает из буфера обмена текст (13 = CF_UNICODETEXT). Берём его, только если он начинается с "http" и не содержит пробелов; иначе пустая строка.
    let url = clip_u16(13).map(|u| u.trim().to_string()).filter(|u| u.starts_with("http") && !u.contains(char::is_whitespace)).unwrap_or_default();
    // Выделенный текст - будет названием ссылки.
    let name = String::from_utf16_lossy(&t[lo..hi.min(t.len())]);
    // Вставляем "[название](адрес)".
    insert(&format!("[{name}]({url})"));
    // n - длина названия в UTF-16.
    let n = name.encode_utf16().count();
    // c - позиция курсора за концом названия и "](" (3 символа) плюс длина адреса.
    let c = lo + n + 3 + if url.is_empty() { 0 } else { url.encode_utf16().count() };
    // Выделяем адрес (чтобы можно было сразу заменить), а если его нет - ставим курсор между скобками.
    set_sel(c - (!url.is_empty()) as usize * url.encode_utf16().count(), c);
}
// Справка: отдельное окно с RichEdit только для чтения, текст - RTF из таблицы (заголовки "#", клавиша -> описание); цвета берутся из темы.
// ===== HELPW, HELPR: окно справки =====
// Два глобальных числа: дескриптор окна справки и дескриптор RichEdit внутри него (0 - окна нет).
static HELPW: AtomicIsize = AtomicIsize::new(0); static HELPR: AtomicIsize = AtomicIsize::new(0); // окно справки и RichEdit в нём
// ===== help: окно справки =====
// ЧТО делает: открывает отдельное окно "Справка" с таблицей горячих клавиш и разметки Markdown. Текст собирается в формате RTF (богатый текст) из таблицы H.
// КОГДА вызывается: кнопка "?" на панели (команда 16). Если окно уже есть - просто возвращает фокус.
// ЧТО МОЖНО МЕНЯТЬ: текст справки - таблица H ниже: пара ("клавиши или образец", "описание"); пара ("#", "Заголовок") - заголовок раздела. Чтобы добавить строку, допишите ещё одну пару ("...", "...") через запятую. Размер окна - числа 640 и 620 (пиксели) ниже.
fn help() {
    // `const` - константа, неизменяемая. `&[(&str, &str)]` - список пар строк (&str - ссылка на текст в программе). Каждая пара - строка справки.
    const H: &[(&str, &str)] = &[
        // Раздел "Файлы и окно": Ctrl+N, Ctrl+S, Ctrl+F, Ctrl+., Ctrl+T, Ctrl+Q, Del.
        ("#", "Файлы и окно"), ("Ctrl+N", "новая заметка в выбранной папке"), ("Ctrl+S", "сохранить (заметка сохраняется и сама)"), ("Ctrl+F", "поиск по именам и тексту"), ("Ctrl+.", "показать / скрыть дерево"), ("Ctrl+T", "тема день / ночь"), ("Ctrl+Q", "выход"), ("Del", "в дереве: удалить в корзину"),
        // Раздел "Форматирование": Ctrl+B/I/U, Ctrl+K, Ctrl+Z/Y, Shift+Enter.
        ("#", "Форматирование"), ("Ctrl+B / I / U", "жирный, курсив, подчёркнутый"), ("Ctrl+K", "ссылка"), ("Ctrl+Z / Y", "отмена и возврат"), ("Shift+Enter", "перенос строки внутри ячейки таблицы"),
        // Раздел "Окно": мини-режим, значок заголовка, поле имени, правая кнопка в дереве.
        ("#", "Окно"), ("Крестик", "в мини-режим: значок на краю экрана, клик разворачивает, правая кнопка - меню"), ("Значок слева", "от заголовка: свернуть и развернуть раздел"), ("Поле над текстом", "имя файла; Enter или уход фокуса переименовывает, Esc отменяет"), ("ПКМ в дереве", "заметка и папка здесь, переименовать (F2), удалить, показать в Проводнике"),
        // Раздел "Разметка Markdown": примеры синтаксиса.
        ("#", "Разметка Markdown"), ("# ## ###", "заголовки"), ("**текст**", "жирный"), ("*текст*", "курсив"), ("~~текст~~", "зачёркнутый"), ("==текст==", "выделение"), ("`код`", "код в строке; ``` - блок кода с кнопкой копирования"), ("> текст", "цитата; > [!note] - выноска (tip, warning, danger)"), ("- [ ]", "задача, клик по квадрату отмечает"), ("| a | b |", "таблица, правая кнопка - строки и столбцы"), ("\\(a_1\\)", "формула"), ("[текст](адрес)", "ссылка; Ctrl+клик открывает в браузере"),
    ];
    // Если окно справки уже открыто (IsWindow проверяет, что оно живо), даём фокус его тексту и выходим.
    if HELPW.load(Relaxed) != 0 && unsafe { IsWindow(HELPW.load(Relaxed)) } != 0 { unsafe { SetFocus(HELPR.load(Relaxed)); } return; }
    // Два замыкания в кортеже. c: число-цвет (младший байт - красный, затем зелёный, синий: то есть формат BGR 0xBBGGRR) -> RTF-текст "\red..\green..\blue..". esc: безопасно записывает текст в RTF - обычные ASCII-символы как есть, остальные (кириллица) как \uNNNN?, а символы \ { } пропускает через код.
    let (c, esc) = (|c: u32| format!("\\red{}\\green{}\\blue{}", c & 255, c >> 8 & 255, c >> 16 & 255), |t: &str| t.chars().map(|ch| if ch.is_ascii() && !"\\{}".contains(ch) { ch.to_string() } else { format!("\\u{}?", ch as u32 as i16) }).collect::<String>());
    // b - строка RTF-документа: шрифт UI (имя шрифта интерфейса), второй шрифт Consolas для клавиш, таблица цветов из темы th(1), th(4), th(5), размер \fs22 (11 пт), отступ и табуляция.
    let mut b = format!("{{\\rtf1\\ansi\\deff0{{\\fonttbl{{\\f0 {UI};}}{{\\f1 Consolas;}}}}{{\\colortbl;{};{};{};}}\\f0\\fs22\\cf1\\li200\\tx2600 ", c(th(1)), c(th(4)), c(th(5)));
    // Перебираем строки справки: k - клавиши, d - описание.
    for (k, d) in H {
        // Заголовок раздела: крупный (\fs28) жирный цветом 2. Иначе строка: клавиши шрифтом Consolas цветом 3, табуляция, описание.
        if *k == "#" { b += &format!("\\par\\fs28\\b\\cf2 {}\\b0\\cf1\\fs22\\par", esc(d)); } else { b += &format!("\\f1\\cf3 {}\\f0\\cf1\\tab {}\\par", esc(k), esc(d)); }
    }
    // Закрываем RTF-документ скобкой }.
    b.push('}');
    // Превращаем строку в байты и добавляем нулевой байт в конце (конец строки для WinAPI).
    let b = [b.as_bytes(), &[0]].concat();
    // Дальше вызовы WinAPI (создание окон) - блок unsafe.
    unsafe {
        // Окно-хозяин с заголовком и RichEdit внутри: у самого RichEdit бит 0x400000 (часть WS_CAPTION) означает ES_VERTICAL - текст шёл вертикально.
        // m - главное окно, sz - размер окна справки в пикселях (640 x 620 с учётом масштаба экрана; px пересчитывает под DPI).
        let (m, sz) = (MAIN.load(Relaxed), (px(MAIN.load(Relaxed), 640), px(MAIN.load(Relaxed), 620)));
        // Создаём окно-хозяин класса "JotHelp" с заголовком "Справка". Стиль 0x10C8_0000 = видимое, с заголовком и системным меню. Позиция i32::MIN = "выбери сам" (CW_USEDEFAULT).
        let host = CreateWindowExW(0, w("JotHelp").as_ptr(), w("Справка").as_ptr(), 0x10C8_0000, i32::MIN, i32::MIN, sz.0, sz.1, m, 0, GetModuleHandleW(null()), null_mut()); // VISIBLE | CAPTION | SYSMENU
        // Не создалось - выходим.
        if host == 0 { return; }
        // rc - прямоугольник клиентской области окна (4 числа: левый, верх, правый, низ).
        let mut rc = [0i32; 4];
        GetClientRect(host, &mut rc);
        // Создаём внутри него RichEdit (класс RICHEDIT50W) на всю клиентскую область: стили - дочернее, видимое, полоса прокрутки, многострочное, только чтение.
        let h = CreateWindowExW(0, w("RICHEDIT50W").as_ptr(), null(), 0x5020_0000 | 4 | 0x800 | 0x1000, 0, 0, rc[2], rc[3], host, 0, GetModuleHandleW(null()), null_mut()); // CHILD | VISIBLE | VSCROLL | MULTILINE | READONLY | WANTRETURN
        // Запоминаем дескрипторы окон справки.
        HELPW.store(host, Relaxed); HELPR.store(h, Relaxed);
        // Цвет фона справки - как фон темы th(0).
        SendMessageW(h, EM_SETBKGNDCOLOR, 0, th(0) as isize);
        // Поля слева и справа по 20 пикселей (EM_SETMARGINS; 3 = левое | правое).
        SendMessageW(h, 0xD3, 3, 20 | 20 << 16); // EM_SETMARGINS
        // EM_SETTEXTEX: загружаем RTF-текст в окно.
        SendMessageW(h, 0x461, &[0u32, 0] as *const u32 as usize, b.as_ptr() as isize); // EM_SETTEXTEX: текст, начинающийся с {\rtf, читается как RTF
        // Тёмная или светлая тема для полосы прокрутки (по флагу DARK).
        SetWindowTheme(h, w(if DARK.load(Relaxed) { "DarkMode_Explorer" } else { "Explorer" }).as_ptr(), null());
        // Фокус в окно справки (Esc закрывает её - см. цикл сообщений в main).
        SetFocus(h);
    }
}
// ===== theme: переключить тему день / ночь =====
// КОГДА вызывается: Ctrl+T или кнопка панели (команда 15). Меняет флаг DARK и перекрашивает всё.
fn theme() {
    // fetch_xor(true) переворачивает флаг: светлая <-> тёмная.
    DARK.fetch_xor(true, Relaxed);
    // WM_SETREDRAW выключен: пока меняем цвета, редактор не рисуется (нет мелькания).
    send(0xB, 0, 0); // WM_SETREDRAW off: старый чёрный текст не мелькает до перекраски
    // Новый цвет фона редактора.
    send(EM_SETBKGNDCOLOR, 0, th(0) as isize);
    // Если доступен ITextDocument, пересобираем шаблоны форматирования под новые цвета (build_templates).
    if DOC.load(Relaxed) != 0 { build_templates(); }
    // Перекрашиваем остальные части окна.
    apply_theme();
    // Полная перестилизация текста.
    restyle(true);
    // Включаем перерисовку обратно и просим перерисовать редактор.
    send(0xB, 1, 0); unsafe { InvalidateRect(RICH.load(Relaxed), null(), 1); }
}
// Подсказка с адресом ссылки под курсором: один инструмент на весь редактор, текст запрашивается при показе (TTN_GETDISPINFOW -> tip_text); пустой текст подсказку не показывает.
// ===== link_tip: подсказка с адресом ссылки =====
// Создаёт один инструмент-подсказку (tooltip) для всего редактора; её текст запрашивается в момент показа (см. tip_text). Вызывается один раз при создании окна (WM_CREATE).
fn link_tip(main: isize, rich: isize) {
    unsafe {
        // Создаём окно подсказок класса tooltips_class32 (стиль 0x8000_0003 - всплывающее, без анимации и т.п.).
        let tt = CreateWindowExW(8, w("tooltips_class32").as_ptr(), null(), 0x8000_0003, 0, 0, 0, 0, main, 0, 0, null_mut());
        // TTM_SETMAXTIPWIDTH: максимальная ширина подсказки 480 пикселей (ЧТО МОЖНО МЕНЯТЬ: число 480).
        SendMessageW(tt, 0x418, 0, px(main, 480) as isize); // TTM_SETMAXTIPWIDTH
        // ti - описание инструмента: привязка к редактору; text = -1 означает "текст запрошу позже" (LPSTR_TEXTCALLBACK).
        let ti = TipInfo { cb: size_of::<TipInfo>() as u32, flags: 0x11, hwnd: main, id: rich as usize, rc: [0; 4], inst: 0, text: -1isize as *const u16, param: 0, res: 0 }; // TTF_IDISHWND | TTF_SUBCLASS, LPSTR_TEXTCALLBACK
        // TTM_ADDTOOLW: добавляем инструмент.
        SendMessageW(tt, 0x432, 0, &ti as *const TipInfo as isize); // TTM_ADDTOOLW
        // Запоминаем окно подсказки.
        LTIP.store(tt, Relaxed);
    }
}
// ===== tip_text: текст подсказки =====
// Вызывается, когда подсказка собирается показаться (TTN_GETDISPINFOW): ищет ссылку под курсором и подставляет её адрес.
fn tip_text(lp: isize) {
    // c - курсор, h - редактор.
    let (mut c, h) = ([0i32; 2], RICH.load(Relaxed));
    // Позиция курсора в координатах редактора.
    unsafe { GetCursorPos(&mut c); ScreenToClient(h, &mut c); }
    // t - общий буфер текста подсказки под замком.
    let mut t = TIP.lock().unwrap();
    // link_at ищет ссылку в этой точке; если нет - пустая строка (один нуль).
    *t = link_at(h, c).map_or(vec![0], |u| w(&u));
    // Записываем адрес текста в поле lpszText структуры (смещение 3 слова после заголовка).
    unsafe { *(lp as *mut isize).add(3) = t.as_ptr() as isize; } // NMTTDISPINFOW.lpszText: сразу после NMHDR (24 байта)
}
// ===== Мини-режим: значок вместо окна. Клик - развернуть, правая кнопка - меню, протяжка - перенос; у края монитора значок наполовину спрятан и выезжает под курсором =====
// Положение значка и прямоугольник окна живут только в сеансе (P4). Окно разворачивается на том мониторе, где лежит значок, с тем же смещением и размером.
// ===== MINI, QUIT, MINION, MENUON: состояние мини-режима =====
// Мини-режим: вместо окна на краю экрана маленький значок. MINI - окно значка; QUIT - флаг "выходим по-настоящему" (иначе крестик сворачивает в мини-режим); MINION - мини-режим включён; MENUON - меню значка открыто.
static MINI: AtomicIsize = AtomicIsize::new(0); static QUIT: AtomicBool = AtomicBool::new(false); static MINION: AtomicBool = AtomicBool::new(false); static MENUON: AtomicBool = AtomicBool::new(false); static MEDGE: AtomicUsize = AtomicUsize::new(2); // край: 0 лево, 1 право, 2 верх, 3 низ
// NORM - прямоугольник обычного окна перед сворачиванием; MPOS - положение значка; MDRAG - состояние протяжки значка мышью.
static NORM: Mutex<[i32; 4]> = Mutex::new([0; 4]); static MPOS: Mutex<Option<[i32; 2]>> = Mutex::new(None); static MDRAG: Mutex<Option<([i32; 2], [i32; 2], bool)>> = Mutex::new(None);
// ===== wrect: прямоугольник окна =====
// Возвращает [левый, верх, правый, низ] окна на экране (GetWindowRect).
fn wrect(h: isize) -> [i32; 4] { let mut r = [0i32; 4]; unsafe { GetWindowRect(h, &mut r); } r }
// ===== mon: какой монитор у точки =====
// Возвращает монитор, на котором лежит точка pt (MonitorFromPoint). mode - что делать, если точка вне мониторов (0 - вернуть ноль, 1 - основной, 2 - ближайший). Точка передаётся одним 64-битным числом.
fn mon(pt: [i32; 2], mode: u32) -> isize { unsafe { MonitorFromPoint((pt[1] as i64) << 32 | pt[0] as u32 as i64, mode) } } // POINT по значению - одним 64-битным регистром
// ===== work: рабочая область монитора =====
// Возвращает прямоугольник монитора без панели задач. primary = true - основной монитор.
fn work(pt: [i32; 2], primary: bool) -> [i32; 4] { // рабочая область монитора под точкой (или основного)
    // mi - структура MONITORINFO (10 чисел); первое поле - её размер 40 байт.
    let mut mi = [0i32; 10]; mi[0] = 40; // MONITORINFO: cbSize, rcMonitor, rcWork, dwFlags
    // Заполняем структуру. 1 = DEFAULTTOPRIMARY, 2 = DEFAULTTONEAREST.
    unsafe { GetMonitorInfoW(mon(pt, if primary { 1 } else { 2 }), &mut mi); } // DEFAULTTOPRIMARY / DEFAULTTONEAREST
    // Берём из неё рабочую область (поля 5..8).
    [mi[5], mi[6], mi[7], mi[8]]
}
// Спрятанное положение: половина значка за краем. Если за этим краем лежит другой монитор, значок бы просвечивал на нём - тогда не прячем.
// ===== mini_hidden: спрятанное положение значка =====
// Половина значка уезжает за край экрана. Если за этим краем другой монитор - значок остаётся на месте, чтобы не оказаться на чужом экране.
fn mini_hidden(p: [i32; 2], sz: i32) -> [i32; 2] {
    // d - направление к краю (влево, вправо, вверх, вниз) по MEDGE.
    let d = [[-1, 0], [1, 0], [0, -1], [0, 1]][MEDGE.load(Relaxed)];
    // Проверяем, есть ли монитор за краем; если да - возвращаем положение без изменений.
    if mon([p[0] + sz / 2 + d[0] * sz * 3 / 4, p[1] + sz / 2 + d[1] * sz * 3 / 4], 0) != 0 { return p; } // DEFAULTTONULL
    // Иначе сдвигаем значок на половину размера за край.
    [p[0] + d[0] * sz / 2, p[1] + d[1] * sz / 2]
}
// Окно со слоем прозрачности (UpdateLayeredWindow): углы сглаживаются по покрытию пикселя; у региона (SetWindowRgn) края были бы ступенчатыми.
// GDI не пишет альфа-канал, поэтому глиф рисуется на уже закрашенной подложке, а альфа и умножение цвета на неё считаются после.
// Плашка значка: скруглённый квадрат цвета акцента с глифом QuickNote E70B (глиф не проверен глазами). DIB 32 бита с альфой: premul - цвет умножен на альфу (слой окна), иначе обычный ARGB (HICON).
// ===== badge: рисует значок =====
// ЧТО делает: создаёт картинку (битмап) размера sz x sz: скруглённый квадрат цвета акцента th(5) с глифом (символом шрифта Segoe MDL2 Assets, код E70B). premul = true: значения цвета предумножены на прозрачность (так требует UpdateLayeredWindow).
// КОГДА вызывается: mini_draw (значок мини-режима) и set_icons (значок окна).
// ЧТО МОЖНО МЕНЯТЬ: цвет - th(5); глиф - код 0xE70B (в двух местах); скругление - множитель 0.3 у r (больше - круглее); размер глифа - sz / 2.
fn badge(sz: i32, premul: bool) -> isize {
    // Блок unsafe: вызовы GDI.
    unsafe {
        // sdc - контекст экрана; bi - заголовок битмапа: размер 40, ширина sz, высота -sz (минус - строки сверху вниз), 1 плоскость, 32 бита на пиксель.
        let (sdc, bi) = (GetDC(0), [40, sz, -sz, 1 | 32 << 16, 0, 0, 0, 0, 0, 0]);
        // dc - своя "холст-поверхность" (контекст рисования); bits - указатель на пиксели.
        let (dc, mut bits) = (CreateCompatibleDC(sdc), null_mut::<u32>());
        // Создаём битмап, к пикселям которого есть прямой доступ.
        let bm = CreateDIBSection(dc, bi.as_ptr(), 0, &mut bits, 0, 0);
        // Выбираем битмап в dc (o - прежний объект, вернём в конце).
        let o = SelectObject(dc, bm);
        // pxs - пиксели как список, c - цвет акцента, hs - половина размера, r - радиус скругления (0.3 от размера).
        let (pxs, c, hs, r) = (std::slice::from_raw_parts_mut(bits, (sz * sz) as usize), th(5) as u32, sz as f32 / 2.0, sz as f32 * 0.3);
        // Заливаем весь битмап цветом акцента, переставляя красный и синий байты (формат пикселя BGR).
        pxs.fill((c & 255) << 16 | (c >> 8 & 255) << 8 | (c >> 16 & 255));
        // Создаём шрифт Segoe MDL2 Assets высотой sz/2 (минус - высота символа).
        let f = CreateFontW(-(sz / 2), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe MDL2 Assets").as_ptr());
        // Выбираем шрифт, прозрачный фон текста (режим 1), белый цвет текста 0xFFFFFF.
        SelectObject(dc, f); SetBkMode(dc, 1); SetTextColor(dc, 0xFFFFFF);
        // z - размер глифа.
        let mut z = [0i32; 2];
        // Измеряем глиф.
        GetTextExtentPoint32W(dc, &0xE70Bu16, 1, &mut z);
        // Рисуем глиф по центру.
        TextOutW(dc, (sz - z[0]) / 2, (sz - z[1]) / 2, &0xE70Bu16, 1);
        // Проход по каждому пикселю: считаем расстояние до скруглённого угла.
        for (i, p) in pxs.iter_mut().enumerate() {
            // (x, y) - положение центра пикселя относительно центра картинки.
            let (x, y) = ((i as i32 % sz) as f32 + 0.5 - hs, (i as i32 / sz) as f32 + 0.5 - hs);
            // Насколько пиксель выходит за прямую часть квадрата (для скругления).
            let (dx, dy) = ((x.abs() - (hs - r)).max(0.0), (y.abs() - (hs - r)).max(0.0));
            // a - прозрачность пикселя 0..255: полностью виден внутри, плавный край на границе (сглаживание).
            let a = ((r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) * 255.0) as u32;
            // Записываем пиксель: альфа в старшем байте; при premul цветовые байты умножаются на альфу.
            *p = if premul { a << 24 | (((*p >> 16 & 255) * a / 255) << 16) | (((*p >> 8 & 255) * a / 255) << 8) | ((*p & 255) * a / 255) } else { a << 24 | *p & 0xFF_FFFF };
        }
        // Освобождаем ресурсы GDI (шрифт, контекст, экранный контекст).
        SelectObject(dc, o); DeleteObject(f); DeleteDC(dc); ReleaseDC(0, sdc);
        // Возвращаем битмап.
        bm
    }
}
// ===== mini_draw: показать значок в окне мини-режима =====
// Рисует badge в окно h через UpdateLayeredWindow (окно со слоем прозрачности, скруглённые углы сглажены).
fn mini_draw(h: isize, sz: i32) {
    unsafe {
        // Экранный контекст и битмап значка.
        let (sdc, bm) = (GetDC(0), badge(sz, true));
        // Рабочий контекст.
        let dc = CreateCompatibleDC(sdc);
        // Выбираем битмап.
        let o = SelectObject(dc, bm);
        // Передаём картинку окну. 0x01FF_0000 - BLENDFUNCTION: смешивание AC_SRC_OVER, прозрачность 255, использовать альфа-канал картинки. 2 = ULW_ALPHA.
        UpdateLayeredWindow(h, 0, null(), &[sz, sz], dc, &[0, 0], 0, &0x01FF_0000, 2); // ULW_ALPHA; BLENDFUNCTION: AC_SRC_OVER, 255, AC_SRC_ALPHA
        // Освобождаем ресурсы.
        SelectObject(dc, o); DeleteObject(bm); DeleteDC(dc); ReleaseDC(0, sdc);
    }
}
// Значок окна и панели задач - та же плашка, нарисованная кодом: ни ресурса в exe, ни файла рядом. shortcut: значок файла exe в Проводнике так не задать (нужен ресурс).
// ===== set_icons: значок окна и панели задач =====
// Рисует значок кодом (без файла-ресурса) и устанавливает его окну: большой (32 px) и маленький (16 px). КОГДА: один раз в main после создания окна.
fn set_icons(h: isize) {
    // Цикл по двум размерам: big = 1 для большого значка, 0 для малого.
    for (big, sz) in [(1usize, px(h, 32)), (0, px(h, 16))] {
        unsafe {
            // c - цветной битмап, m - пустая маска (форму задаёт прозрачность c).
            let (c, m) = (badge(sz, false), CreateBitmap(sz, sz, 1, 1, [0u8; 2048].as_ptr() as *const c_void)); // маска пустая: форму задаёт альфа цветного битмапа
            // WM_SETICON: создаём значок из битмапов и назначаем окну.
            SendMessageW(h, 0x80, big, CreateIconIndirect(&[1, 0, m, c])); // WM_SETICON; ICONINFO x64: fIcon, xHotspot, yHotspot, hbmMask, hbmColor
            // Битмапы после создания значка можно удалить.
            DeleteObject(c); DeleteObject(m);
        }
    }
}
// ===== go_mini: свернуть в мини-режим =====
// ЧТО делает: прячет главное окно и показывает маленький значок на краю экрана; освобождает память.
// КОГДА вызывается: крестик окна (WM_CLOSE), кнопка панели (команда 22).
// ЧТО МОЖНО МЕНЯТЬ: размер значка - число 56 (px); при первом запуске он стоит по центру правого края основного монитора.
fn go_mini() {
    // swap(true) ставит флаг и возвращает прежнее значение: если мини-режим уже был - выходим.
    if MINION.swap(true, Relaxed) { return; }
    // Главное окно.
    let m = MAIN.load(Relaxed);
    // Сохраняем текст.
    if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); }
    // Запоминаем прямоугольник обычного окна, чтобы потом вернуть.
    *NORM.lock().unwrap() = wrect(m);
    // Размер значка 56 px с учётом масштаба экрана.
    let sz = px(m, 56);
    // first - положение значка ещё не задано (первый раз).
    let first = MPOS.lock().unwrap().is_none();
    // Первый раз: ставим значок у правого края основного монитора по центру по высоте, край = 1 (правый).
    if first { let a = work([0, 0], true); *MPOS.lock().unwrap() = Some([a[2] - sz, (a[1] + a[3]) / 2 - sz / 2]); MEDGE.store(1, Relaxed); } // в первый раз - по центру справа основного монитора
    // p - положение значка.
    let p = MPOS.lock().unwrap().unwrap();
    unsafe {
        // Если окна значка ещё нет, создаём его (класс JotMini; стили: со слоем прозрачности, окно-инструмент без кнопки на панели задач, поверх всех, без активации).
        if MINI.load(Relaxed) == 0 { MINI.store(CreateWindowExW(0x0808_0088, w("JotMini").as_ptr(), null(), 0x8000_0000, p[0], p[1], sz, sz, 0, 0, GetModuleHandleW(null()), null_mut()), Relaxed); } // LAYERED | TOOLWINDOW (нет кнопки на панели задач) | TOPMOST | NOACTIVATE
        // h - окно значка.
        let h = MINI.load(Relaxed);
        // Рисуем значок.
        mini_draw(h, sz);
        // q - спрятанное положение (половина за краем).
        let q = mini_hidden(p, sz);
        // Ставим значок на место и показываем: -1 = HWND_TOPMOST (поверх всех); 0x50 = SWP_NOACTIVATE | SWP_SHOWWINDOW.
        SetWindowPos(h, -1, q[0], q[1], sz, sz, 0x50); // HWND_TOPMOST; SWP_NOACTIVATE | SWP_SHOWWINDOW
        // Таймер 1 каждые 30 мс - плавный выезд и уезд значка. ЧТО МОЖНО МЕНЯТЬ: 30 (мс) - меньше значит плавнее и чаще.
        SetTimer(h, 1, 30, 0);
        // Прячем главное окно (0 = SW_HIDE) и выключаем таймер 3 (мигание каретки).
        ShowWindow(m, 0); KillTimer(m, 3);
        // Удаляем все узлы дерева (-0x10000 = TVI_ROOT) и очищаем NODES: память освобождается.
        tmsg(0x1101, 0, -0x10000); NODES.lock().unwrap().clear(); // дерево пустеет: память возвращается
        // Просим Windows вернуть неиспользуемую память системе.
        K32EmptyWorkingSet(GetCurrentProcess());
    }
}
// ===== leave_mini: развернуть окно из мини-режима =====
// Возвращает главное окно на место (на том мониторе, где сейчас значок), перестраивает дерево, ставит фокус в редактор. КОГДА: клик по значку или пункт "Развернуть".
fn leave_mini() {
    // m - главное окно, h - значок, n - прежний прямоугольник окна, p - положение значка, sz - размер значка.
    let (m, h, n, p, sz) = (MAIN.load(Relaxed), MINI.load(Relaxed), *NORM.lock().unwrap(), MPOS.lock().unwrap().unwrap_or([0, 0]), px(MAIN.load(Relaxed), 56));
    // wt - рабочая область монитора со значком, wo - монитора, где окно было раньше.
    let (wt, wo) = (work([p[0] + sz / 2, p[1] + sz / 2], false), work([(n[0] + n[2]) / 2, (n[1] + n[3]) / 2], false));
    // Размер окна не больше области монитора.
    let (ww, wh) = ((n[2] - n[0]).min(wt[2] - wt[0]), (n[3] - n[1]).min(wt[3] - wt[1]));
    // Новые координаты окна: то же смещение, но на мониторе значка, и в его границах (clamp).
    let (x, y) = ((n[0] - wo[0] + wt[0]).clamp(wt[0], wt[2] - ww), (n[1] - wo[1] + wt[1]).clamp(wt[1], wt[3] - wh));
    unsafe {
        // Останавливаем таймер значка.
        KillTimer(h, 1);
        // Ставим главное окно на место (0x4 = SWP_NOZORDER).
        SetWindowPos(m, 0, x, y, ww, wh, 0x4); // NOZORDER
        // 5 = SW_SHOW: показываем окно; прячем значок; выводим окно на передний план.
        ShowWindow(m, 5); ShowWindow(h, 0); SetForegroundWindow(m);
        // Снова включаем таймер мигания каретки (530 мс).
        SetTimer(m, 3, 530, 0);
    }
    // Снимаем флаг мини-режима.
    MINION.store(false, Relaxed);
    // Перестраиваем дерево заново (оно было очищено).
    tree_reset();
    let cur = CUR.lock().unwrap().clone(); // замок отпущен до tree_select: тот вызывает open_file, которому нужен тот же замок (из-за этого окно зависало)
    // Выделяем открытую заметку в дереве.
    if let Some(p) = cur { tree_select(tmsg(0x110A, 0, 0), &p); }
    // Пересчитываем расположение частей окна.
    layout();
    // Фокус в редактор.
    unsafe { SetFocus(RICH.load(Relaxed)); }
}
// ===== quit: выйти из программы =====
// Ставит флаг QUIT (чтобы WM_CLOSE не сворачивал в мини-режим), сохраняет несохранённое и уничтожает окно. КОГДА: Ctrl+Q, пункт меню значка "Закрыть программу".
fn quit() { QUIT.store(true, Relaxed); if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); } unsafe { DestroyWindow(MAIN.load(Relaxed)); } }
// Прилипание: значок остаётся внутри рабочей области своего монитора и прижимается к ближайшему краю; дальше таймер прячет его наполовину.
// ===== snap: прилипание значка к краю =====
// После перетаскивания значок остаётся в рабочей области монитора и прижимается к ближайшему краю.
fn snap(h: isize) {
    // Текущий прямоугольник значка.
    let r = wrect(h);
    // a - рабочая область монитора, sz - размер значка.
    let (a, sz) = (work([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2], false), r[2] - r[0]);
    // Координаты, ограниченные областью (clamp).
    let (mut x, mut y) = (r[0].clamp(a[0], a[2] - sz), r[1].clamp(a[1], a[3] - sz));
    // d - расстояния до четырёх краёв.
    let d = [x - a[0], a[2] - sz - x, y - a[1], a[3] - sz - y];
    // e - номер ближайшего края (минимум).
    let e = d.iter().enumerate().min_by_key(|e| e.1).unwrap().0;
    // Прижимаем значок к этому краю.
    match e { 0 => x = a[0], 1 => x = a[2] - sz, 2 => y = a[1], _ => y = a[3] - sz }
    // Запоминаем край.
    MEDGE.store(e, Relaxed);
    // Запоминаем положение.
    *MPOS.lock().unwrap() = Some([x, y]);
}
// ===== mini_proc: оконная процедура значка мини-режима =====
// ЧТО делает: обрабатывает события окна-значка: таймер (выезд/уезд), нажатие мыши, движение (перенос), отпускание (клик или конец переноса), правую кнопку (меню).
// `extern "system"` - функция вызывается самой Windows по соглашению WinAPI. Параметры: h - окно, m - номер сообщения, wp и lp - его параметры. Возвращает число-ответ.
unsafe extern "system" fn mini_proc(h: isize, m: u32, wp: usize, lp: isize) -> isize {
    // Весь код внутри unsafe (вызовы WinAPI).
    unsafe {
        // Выбор по номеру сообщения.
        match m {
            // WM_TIMER: если не тянем значок и меню закрыто - значок выезжает под курсором, без курсора уезжает (шагом в треть оставшегося пути).
            0x113 => { // WM_TIMER: под курсором значок выезжает, без курсора уезжает за край (шагом в треть оставшегося пути)
                // Только если сейчас нет протяжки и меню закрыто.
                if MDRAG.lock().unwrap().is_none() && !MENUON.load(Relaxed) {
                    // r - прямоугольник значка, c - курсор, full - полностью видимое положение.
                    let (r, mut c, full) = (wrect(h), [0i32; 2], MPOS.lock().unwrap().unwrap_or([0, 0]));
                    GetCursorPos(&mut c);
                    // q - цель: если курсор над значком - полное положение, иначе спрятанное.
                    let q = if (r[0]..r[2]).contains(&c[0]) && (r[1]..r[3]).contains(&c[1]) { full } else { mini_hidden(full, r[2] - r[0]) };
                    // st - замыкание "шаг": треть расстояния плюс единица в нужную сторону.
                    let st = |a: i32, b: i32| a + (b - a) / 3 + (b - a).signum();
                    // Если значок не на месте - двигаем его (0x15 = NOSIZE | NOZORDER | NOACTIVATE).
                    if [r[0], r[1]] != q { SetWindowPos(h, 0, if r[0] == q[0] { q[0] } else { st(r[0], q[0]) }, if r[1] == q[1] { q[1] } else { st(r[1], q[1]) }, 0, 0, 0x15); } // NOSIZE | NOZORDER | NOACTIVATE
                }
                // Сообщение обработано - возвращаем 0.
                0
            }
            // WM_LBUTTONDOWN: запоминаем начало протяжки (позиция курсора, положение значка) и захватываем мышь.
            0x201 => { let mut c = [0i32; 2]; GetCursorPos(&mut c); let r = wrect(h); *MDRAG.lock().unwrap() = Some((c, [r[0], r[1]], false)); SetCapture(h); 0 }
            // WM_MOUSEMOVE: протяжка. После порога в 4 пикселя это перенос, а не клик.
            0x200 => { // протяжка: после порога в 4 px это перенос, а не клик
                // Копия состояния протяжки.
                let d = *MDRAG.lock().unwrap();
                // Если протяжка идёт.
                if let Some((s, o, mut mv)) = d {
                    let mut c = [0i32; 2]; GetCursorPos(&mut c);
                    // mv - флаг "это перенос": становится true, когда курсор ушёл дальше 4 px.
                    mv |= (c[0] - s[0]).abs() > 4 || (c[1] - s[1]).abs() > 4;
                    // Сохраняем.
                    *MDRAG.lock().unwrap() = Some((s, o, mv));
                    // Если перенос - двигаем значок за курсором.
                    if mv { SetWindowPos(h, 0, o[0] + c[0] - s[0], o[1] + c[1] - s[1], 0, 0, 0x15); }
                }
                0
            }
            // WM_LBUTTONUP: отпускаем мышь. Если был перенос - прилипание к краю (snap); если просто клик - разворачиваем окно (leave_mini).
            0x202 => { ReleaseCapture(); let d = MDRAG.lock().unwrap().take(); match d { Some((_, _, true)) => snap(h), Some(_) => leave_mini(), None => {} } 0 }
            // WM_RBUTTONUP: правая кнопка - меню "Развернуть" / "Закрыть программу". ЧТО МОЖНО МЕНЯТЬ: тексты пунктов.
            0x205 => { // WM_RBUTTONUP: меню
                // Меню и курсор.
                let (mn, mut c) = (CreatePopupMenu(), [0i32; 2]);
                GetCursorPos(&mut c);
                // Добавляем два пункта с номерами 1 и 2.
                AppendMenuW(mn, 0, 1, w("Развернуть").as_ptr()); AppendMenuW(mn, 0, 2, w("Закрыть программу").as_ptr());
                // Иначе меню не закрывается щелчком мимо.
                SetForegroundWindow(h); // иначе меню не закрывается щелчком мимо
                // Пока меню открыто, значок не уезжает.
                MENUON.store(true, Relaxed); // пока меню открыто, значок не уезжает из-под него
                // Показываем меню; 0x102 = TPM_RETURNCMD | TPM_RIGHTBUTTON; id - выбранный пункт.
                let id = TrackPopupMenu(mn, 0x102, c[0], c[1], 0, h, null()); // TPM_RETURNCMD | TPM_RIGHTBUTTON
                MENUON.store(false, Relaxed);
                DestroyMenu(mn);
                // 1 - развернуть, 2 - выйти.
                match id { 1 => leave_mini(), 2 => quit(), _ => {} }
                0
            }
            // Все остальные сообщения - стандартная обработка Windows.
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
// ===== browse_cb: обратный вызов окна выбора папки =====
// Windows вызывает её во время диалога выбора папки. Когда диалог открылся (m == 1, BFFM_INITIALIZED), отправляем ему сообщение BFFM_SETSELECTIONW (0x467): выделить и раскрыть текущую папку d.
unsafe extern "system" fn browse_cb(h: isize, m: u32, _lp: isize, d: isize) -> i32 { if m == 1 { unsafe { SendMessageW(h, 0x467, 1, d); } } 0 } // BFFM_INITIALIZED -> BFFM_SETSELECTIONW(TRUE, path)
// ===== command: выполнение команд панели и клавиш =====
// ЧТО делает: по номеру команды id делает действие. Номера приходят от кнопок панели (WM_COMMAND) и из горячих клавиш в main.
// ЧТО МОЖНО МЕНЯТЬ: чтобы привязать кнопку к другому действию, поменяйте вызов в нужной ветке ниже. Чтобы добавить новую команду: добавьте ветку `номер => действие,` и кнопку с этим номером в панель.
// Номера: 1 - сменить папку, 2 - новая заметка, 3 - заметка дня, 4 - удалить, 5 - режим чтения, 6/7 - шрифт больше/меньше, 8-14 - форматирование, 15 - тема, 16 - справка, 17 - поверх окон, 18 - дерево, 19/20 - поиск, 21 - таблица, 22 - мини-режим, 23 - чек-лист.
fn command(id: usize) {
    // Выбор по номеру команды.
    match id {
        // Показать/скрыть дерево (Ctrl+.): переворачиваем флаг SBOFF и пересчитываем раскладку.
        18 => { SBOFF.fetch_xor(true, Relaxed); layout(); } // Ctrl+. или кнопка: показать/скрыть дерево
        // Новый корень заметок: окно выбора папки.
        1 => { // новый корень: заметка сохраняется, окно запускается заново с папкой в аргументе (корень задаётся один раз на процесс)
            // Буфер из 260 u16 для пути (MAX_PATH).
            let mut name = [0u16; 260];
            // Заголовок диалога "Папка заметок" (ЧТО МОЖНО МЕНЯТЬ: текст).
            let ttl = w("Папка заметок");
            // Текущий корень как UTF-16 для диалога.
            let cur = w(&ROOT.get().unwrap().to_string_lossy()); // BFFM_INITIALIZED выделит и раскроет текущий корень
            // bi - структура BROWSEINFOW: окно-хозяин, буфер имени, заголовок, флаг 1 (BIF_RETURNONLYFSDIRS - только папки), функция browse_cb и текущая папка.
            let bi = [MAIN.load(Relaxed) as usize, 0, name.as_mut_ptr() as usize, ttl.as_ptr() as usize, 1, browse_cb as *const () as usize, cur.as_ptr() as usize, 0]; // BROWSEINFOW; BIF_RETURNONLYFSDIRS
            unsafe {
                // Показываем диалог; pidl - выбранная папка (0 - отмена).
                let pidl = SHBrowseForFolderW(&bi);
                // Если выбрали - превращаем в путь.
                if pidl != 0 && SHGetPathFromIDListW(pidl, name.as_mut_ptr()) != 0 {
                    // d - строка пути.
                    let d = String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0).unwrap_or(260)]);
                    // Если папка другая, запускаем второй экземпляр программы с этой папкой в аргументе и закрываем текущий окно (WM_CLOSE).
                    if d.to_lowercase() != ROOT.get().unwrap().to_string_lossy().to_lowercase() && std::process::Command::new(std::env::current_exe().unwrap_or_default()).arg(d).spawn().is_ok() { SendMessageW(MAIN.load(Relaxed), WM_CLOSE, 0, 0); }
                }
            }
        }
        // 2: новая заметка, 3: заметка за сегодня, 4: удалить выбранное.
        2 => create_note(false), 3 => create_note(true), 4 => delete_sel(),
        // 5: переключить режим только чтения и перестилизовать.
        5 => { READ.fetch_xor(true, Relaxed); restyle(true); }
        // 6 / 7: размер шрифта +1 / -1 пункт; предел 8..28 (ЧТО МОЖНО МЕНЯТЬ: числа 1.0, 8.0, 28.0). Значение хранится как биты числа f32 в BASE. Затем пересобираем шаблоны и перестилизуем.
        6 | 7 => { BASE.store((base_pt() + if id == 6 { 1.0 } else { -1.0 }).clamp(8.0, 28.0).to_bits(), Relaxed); if DOC.load(Relaxed) != 0 { build_templates(); } restyle(true); }
        // 8: ** жирный, 9: * курсив, 10: подчёркнутый, 11: ~~ зачёркнутый, 12: ` код, 13: == выделение, 14: ссылка.
        8 => wrap_sel("**", "**"), 9 => wrap_sel("*", "*"), 10 => wrap_sel("<u>", "</u>"), 11 => wrap_sel("~~", "~~"), 12 => wrap_sel("`", "`"), 13 => wrap_sel("==", "=="), 14 => link_cmd(),
        // 15: тема, 16: справка.
        15 => theme(), 16 => help(),
        // 17: "поверх всех окон": переворачиваем PIN и ставим окно в TOPMOST (-1) или NOTOPMOST (-2).
        17 => { let p = !PIN.fetch_xor(true, Relaxed); unsafe { SetWindowPos(MAIN.load(Relaxed), if p { -1 } else { -2 }, 0, 0, 0, 0, 0x13); } } // HWND_TOPMOST / NOTOPMOST; NOSIZE | NOMOVE | NOACTIVATE
        // 19: открыть поиск (если ещё не открыт): показываем поле, фокус и выделяем весь текст в нём; если запрос не пуст - сразу ищем.
        19 if !SEARCH.load(Relaxed) => { SEARCH.store(true, Relaxed); layout(); unsafe { SetFocus(FIND.load(Relaxed)); SendMessageW(FIND.load(Relaxed), 0xB1, 0, -1); } if !query().is_empty() { find_changed(); } } // EM_SETSEL(всё)
        // 20 (и 19 при открытом поиске): закрыть поиск, вернуть дерево.
        19 | 20 => { // закрыть поиск: дерево папок возвращается
            // Очищаем поле поиска, выключаем таймер 4, возвращаем фокус в редактор.
            unsafe { SetWindowTextW(FIND.load(Relaxed), w("").as_ptr()); KillTimer(MAIN.load(Relaxed), 4); SetFocus(RICH.load(Relaxed)); }
            // Снимаем флаг поиска, пересчитываем раскладку, перестраиваем дерево.
            SEARCH.store(false, Relaxed); layout(); tree_reset();
        }
        // 21: вставить таблицу, 23: чек-лист, 22: мини-режим.
        21 => new_table(),
        23 => checklist(),
        22 => go_mini(),
        // Неизвестная команда - ничего.
        _ => {}
    }
    // После любой команды перерисовываем панель кнопок (чтобы обновить состояние нажатых).
    unsafe { InvalidateRect(BAR.load(Relaxed), null(), 0); }
}
// ===== fold: символ в нижний регистр =====
// Нужна для поиска без учёта регистра (работает и с кириллицей).
fn fold(c: u16) -> u16 { char::from_u32(c as u32).and_then(|ch| ch.to_lowercase().next()).map_or(c, |l| l as u32 as u16) } // без учёта регистра, для кириллицы тоже
// ===== query: текст запроса поиска =====
// Читает поле поиска (до 256 символов) и возвращает его в нижнем регистре в виде списка UTF-16.
fn query() -> Vec<u16> { let mut b = [0u16; 256]; let n = unsafe { GetWindowTextW(FIND.load(Relaxed), b.as_mut_ptr(), 256) }.max(0) as usize; b[..n].iter().map(|&c| fold(c)).collect() }
// Переход к совпадению в открытой заметке: step 0 с from_caret - первое от каретки (при наборе запроса), иначе соседнее по кругу. Совпадение выделяется и ставится примерно в середину окна.
// ===== find_jump: перейти к совпадению =====
// ЧТО делает: ищет запрос в открытой заметке, выделяет совпадение и прокручивает к нему. step - на сколько совпадений сдвинуться (1 дальше, -1 назад); from_caret - искать первое совпадение от курсора. Показывает "k из N" или "Нет совпадений".
fn find_jump(step: i32, from_caret: bool) {
    // q - запрос, t - текст заметки в нижнем регистре.
    let (q, t) = (query(), get_editor_text().into_iter().map(fold).collect::<Vec<_>>());
    // m - позиции всех совпадений.
    let mut m = vec![];
    // Простой поиск без пересечений: идём по тексту и сравниваем кусок с запросом.
    if !q.is_empty() { let mut i = 0; while i + q.len() <= t.len() { if t[i..i + q.len()] == q[..] { m.push(i); i += q.len(); } else { i += 1; } } }
    // Запоминаем, что совпадений нет (поле поиска станет красным).
    NOMATCH.store(!q.is_empty() && m.is_empty(), Relaxed);
    // Если совпадений нет - пишем "Нет совпадений" (ЧТО МОЖНО МЕНЯТЬ: текст) и выходим.
    if m.is_empty() { unsafe { SetWindowTextW(SRCH[0].load(Relaxed), w(if q.is_empty() { "" } else { "Нет совпадений" }).as_ptr()); } return; }
    // c - позиция курсора.
    let c = sel()[0].max(0) as usize;
    // k - номер совпадения: первое после курсора или соседнее по кругу (rem_euclid не даёт выйти за границы).
    let k = if from_caret { m.iter().position(|&p| p >= c).unwrap_or(0) } else { (CURM.load(Relaxed) as i32 + step).rem_euclid(m.len() as i32) as usize };
    // Запоминаем текущее совпадение.
    CURM.store(k, Relaxed);
    // Показываем "k из N" на счётчике поиска (формат "{} из {}" - можно менять).
    unsafe { SetWindowTextW(SRCH[0].load(Relaxed), w(&format!("{} из {}", k + 1, m.len())).as_ptr()); }
    // Выделяем найденный текст.
    set_sel(m[k], m[k] + q.len());
    // rc - размер окна редактора, top - позиция прокрутки.
    let (mut rc, mut top) = ([0i32; 4], [0i32; 2]);
    unsafe { GetClientRect(RICH.load(Relaxed), &mut rc); }
    // Читаем текущую прокрутку.
    send(EM_GETSCROLLPOS, 0, top.as_mut_ptr() as isize);
    // Меняем так, чтобы совпадение оказалось посередине окна (по высоте).
    top[1] = (top[1] + pos(m[k]).1 - rc[3] / 2).max(0);
    // Прокручиваем.
    send(EM_SETSCROLLPOS, 0, top.as_ptr() as isize);
}
// ===== find_changed: запрос поиска изменился =====
// Вызывается по таймеру после паузы в наборе. Обновляет результаты в дереве (имена и текст) и прыгает к первому совпадению в открытой заметке.
fn find_changed() {
    // Если поиск не открыт - ничего.
    if !SEARCH.load(Relaxed) { return; }
    let q = String::from_utf16_lossy(&query());
    // Пустой запрос - обычное дерево, иначе дерево с результатами поиска.
    if q.trim().is_empty() { tree_reset(); } else { tree_search(q.trim()); }
    // Прыжок к совпадению.
    find_jump(0, true);
}
// Стили Common Controls v6 (тема дерева, подсказки, заглушка в поле поиска) без ресурсов и build.rs: манифест во временном файле + контекст активации.
// ===== visual_styles: современный вид элементов Windows =====
// Включает стили Common Controls версии 6 (тема дерева, подсказки, подпись в поле поиска) без файла-ресурса: манифест пишется во временный файл, из него создаётся контекст активации, затем файл удаляется. КОГДА: один раз в main до создания окон.
fn visual_styles() {
    // m - путь временного файла манифеста (с номером процесса в имени).
    let m = std::env::temp_dir().join(format!("jot-{}.manifest", std::process::id()));
    // xml - текст манифеста (r#"..."# - сырая строка, внутри можно использовать кавычки).
    let xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency></assembly>"#;
    unsafe {
        // Если записали файл:
        if std::fs::write(&m, xml).is_ok() {
            // путь в UTF-16;
            let p = w(&m.to_string_lossy());
            // создаём контекст активации (структура ACTCTXW);
            let h = CreateActCtxW(&[56, p.as_ptr() as usize, 0, 0, 0, 0, 0]); // ACTCTXW x64: cbSize, dwFlags, lpSource, ...
            // если создан - активируем его (ck - запоминает ключ);
            if h != -1 { let mut ck = 0usize; ActivateActCtx(h, &mut ck); }
            // файл больше не нужен - удаляем.
            let _ = std::fs::remove_file(&m); // контекст уже собран: файл не нужен и не остаётся в %TEMP%
        }
        // Инициализируем классы дерева (0x02) и панелей (0x04).
        InitCommonControlsEx(&[8, 0x02 | 0x04]); // ICC_TREEVIEW_CLASSES | ICC_BAR_CLASSES
    }
}
// Щель между деревом и редактором (5 px), за которую тянут разделитель.
// ===== in_gap: попала ли точка в щель разделителя =====
// Щель между деревом и редактором шириной 5 px (число 5), за которую тянут разделитель. Возвращает true, если точка p (в окне m) в щели: дерево включено, p[0] между краем дерева (SBW) и ещё 5 px, ниже панели (34 px).
// ЧТО МОЖНО МЕНЯТЬ: ширина щели - 5; высота панели - 34 (согласуется с layout); начальная ширина дерева - SBW (ищите в начале файла).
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
            0x8001 => return root_id(), // запрос второго запуска: какой корень у этого окна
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
            0x11 => { if send(EM_GETMODIFY, 0, 0) != 0 { save_file(); } return 1; } // WM_QUERYENDSESSION: заметка сохраняется до выключения Windows
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
    0
}

fn main() {
    let arg = std::env::args_os().nth(1).map(PathBuf::from);
    let (root, file) = match arg {
        Some(p) if p.is_dir() => (p, None),
        Some(p) => (p.parent().filter(|d| !d.as_os_str().is_empty()).map_or_else(|| std::env::current_dir().unwrap_or_default(), |d| d.to_path_buf()), Some(p)),
        None => (std::env::current_exe().unwrap().parent().map_or_else(|| PathBuf::from("."), |d| d.to_path_buf()), None),
    };
    ROOT.set(root).ok();
    unsafe {
        let o = other_instance();
        if o != 0 { // уже запущен: передаём файл (если он был в аргументах) и выходим
            if let Some(f) = &file { let d: Vec<u16> = f.to_string_lossy().encode_utf16().collect(); SendMessageW(o, 0x4A, 0, [0usize, d.len() * 2, d.as_ptr() as usize].as_ptr() as isize); }
            else { SendMessageW(o, 0x4A, 0, [0usize, 0, 0].as_ptr() as isize); }
            return;
        }
        SetProcessDpiAwarenessContext(-4); // PER_MONITOR_AWARE_V2; в рантайме, чтобы не тащить манифест и build.rs
        visual_styles();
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
                        101 => save_file(),
                        102 => quit(),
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

