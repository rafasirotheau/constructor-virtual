# Clean-Room Behavioral Specification: Constructor Virtual de Circuitos Digitales 0.9.7

> **Scope & Clean-Room Boundary:** This specification describes the complete observable behavior, UI structure, state machines, electrical simulation semantics, file formats, persistence model, and error handling of `ConstructorVirtualDeCircuitos.exe` (Version `0.9.7`) for clean-room reimplementation on another OS (e.g., Linux). **No source code, machine code, or binary/bitmap assets are copied.** Every requirement cites its reverse-engineering evidence from static analysis via REA. Anything not directly confirmed is explicitly marked `UNKNOWN`.

---

## 1. Target Identity & Evidence Index

| Property | Value | Evidence |
| --- | --- | --- |
| Target Executable | `ConstructorVirtualDeCircuitos.exe` | REA `open_binary` / `inspect_artifact` (`ev_059676d9...`) |
| Architecture / Format | 32-bit x86 Win32 PE (`PE32`, machine `0x014c`) | `inspect_with_objdump` (`ev_74a6a338...`) |
| File Size | `2,541,180` bytes (matches dialog build number `2541180`) | `inspect_artifact`, `DIALOGOAYUDA` (`ev_efb6b773...`) |
| SHA-256 | `ea56cc14e73f51bf69576ff721f5295c5b8f156e2ace77fc97e98e1a27ef2d2c` | `inspect_artifact` |
| Toolchain / Symbols | MinGW GCC C++ (unstripped symbol table: 610 user functions in `.text` `0x401290..0x428270`; no DWARF debug info; not .NET/managed) | `inspect_with_objdump` (`ev_9c095e96...`), `inspect_dwarf_units` (`ev_7b5e70e1...`), `inspect_managed_artifact` (`ev_81fbd4d1...`) |
| PE Sections | `.text` (`0x401000`, `0x67c74`), `.data` (`0x469000`, `0x1e0`), `.rdata` (`0x46a000`, `0x4d14`), `.bss` (`0x46f000`, `0x89f0`), `.idata` (`0x478000`, `0xf34`), `.rsrc` (`0x479000`, `0x1af414`) | `inspect_with_objdump` (`ev_74a6a338...`) |
| Imported DLLs (6 total) | `COMCTL32.DLL` (3), `COMDLG32.DLL` (3), `GDI32.dll` (17), `KERNEL32.dll` (20), `msvcrt.dll` (54), `USER32.dll` (35). **No networking (`WS2_32`/`WININET`) or Registry (`ADVAPI32`) DLLs.** | `inspect_pe_imports` (`ev_0d7bf925...`) |
| Embedded Resources (48 total) | 44 `RT_BITMAP` (IDs `60, 1000, 1002..1012, 2001..2010, 2200..2203, 2250..2251, 2300..2307, 2400..2406`), 1 `RT_ICON` (`1`), 1 `RT_GROUP_ICON` (`120`), 1 `RT_MENU` (`50`), 1 `RT_DIALOG` (`DIALOGOAYUDA`) | `inspect_pe_resources` (`ev_3a2710c6...`) |
| Companion Documentation | `Simulador097.pdf` (*Manual de Usuario, Versión 1.0.1*, 20 Sept 2010, 16 pp.) — **note version skew:** describes commercial v1.0 features, several of which are absent from shipped v0.9.7 binary (reconciled in §10) | `Simulador097.pdf` pp. 1–16 |

---

## 2. User-Visible Screens, Windows & UI Layout

### 2.1 Window Hierarchy

1. **Main Application Frame** (`ConstructorVirtual`, window procedure `WndProc` @ `0x404ed8`, created in `WinMain` @ `0x404b40`):
   - **Title:** `"Constructor Virtual y Simulador de Circuitos Digitales 0.9.7"` (`.rdata` `0x46a014`).
   - **Title updates dynamically:**
     - On `Nuevo` (`101`): changes to `"Nuevo circuito"` (`0x46a14d`, `WndProc` @ `0x405e4e`).
     - On successful `Recuperar...` (`102`) or `Almacenar` (`103`/`104`): changes to the full path of the active `.txt` file (`SetWindowTextA` in `RecuperaCircuito` @ `0x40888a` and `GuardaCircuito` @ `0x409b2e`).
   - **Initial Geometry:** Position `(0, 0)`, outer window size `1024 × 740` px (`0x400 × 0x2e4`), standard resizable overlapped window with title bar, system menu, minimize/maximize/close buttons (`WS_OVERLAPPEDWINDOW` `0xcf0000`, `WS_EX_APPWINDOW` `0x40000`) (`WinMain` @ `0x404b40`).
   - **Menu Bar:** Resource ID `50` (Section 2.2).
   - **Application Icon:** Group Icon resource ID `120` (`WinMain` @ `0x404b40`).
   - **Child Controls:**
     - **Top Toolbar** (control ID `800` / `0x320`, Section 2.3).
     - **Bottom Status Bar** (control ID `900` / `0x384`, Section 2.4).
     - **Central Scrollable Workspace** (`ConstructorCliente` / `"MesaDeTrabajo"`, window procedure `ClientWndProc` @ `0x407202`, Section 2.5), resized automatically on `WM_SIZE` (`0x406c26`) to occupy the region between toolbar bottom and status bar top.

2. **Startup & Help Modal Dialog (`DIALOGOAYUDA`)** (`DlgAyuda` @ `0x404e92`, resource `DIALOGOAYUDA` `ev_efb6b773...`):
   - **Display Triggers:**
     1. Automatically displayed **modally on application startup**, immediately after showing the main window and before entering the main event loop (`WinMain` @ `0x404b40`).
     2. On demand via menu `Ayuda -> Contacto..` (ID `300`, `WndProc` @ `0x404ed8`).
   - **Window Properties:** Title `"Información"`, dialog units rect `(200, 50, 180, 145)`, font `8pt MS Sans Serif`, style `0x90c800c4` (`WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME`).
   - **Content (9 centered static labels + 1 dismiss button):**
     - `Constructor Virtual sobre Protoboards`
     - `y Simulador de Circuitos Digitales`
     - `Versión 0.9.7 (2541180) - Mayo de 2011`
     - `© Arturo Javier  Miguel de Priego  Paz Soldán`
     - `www.tourdigital.net`
     - `arturo@tourdigital.net`
     - `amiguel@pucp.edu.pe`
     - *(blank line)*
     - `Hagamos un mundo mejor`
     - Button (ID `1` / `IDOK`): `"¡ Vamo' Pa' Chincha Familia !"` — closes the modal dialog (`EndDialog(hwnd, 1)` @ `0x404e92`). Closing via window `X` / `WM_CLOSE` also dismisses it.
   - *(Clean-room note: For a clone, the About dialog structure/behavior can be preserved while updating author/version text as desired.)*

3. **Standard System Modal Dialogs:**
   - **Open File Dialog** (`GetOpenFileNameA` in `RecuperaCircuito` @ `0x40888a`, Section 7.2).
   - **Save File As Dialog** (`GetSaveFileNameA` in `GuardaCircuitoComo` @ `0x409968`, Section 7.2).
   - **Color Picker Dialog** (`ChooseColorA` in `Cables::Color` @ `0x403bc2`, Section 2.3 & 8).
   - **Alert / Confirmation Dialogs** (22 `MessageBoxA` call sites, Section 9).

---

### 2.2 Complete Menu Bar Hierarchy (`MENU 50`)

Decoded verbatim from PE resource `RT_MENU` ID `50` (`inspect_pe_resources`, `.rsrc` decode):

1. **`&Circuitos`** (mnemonic `Alt+C` via `&` prefix):
   - `101` — `Nuevo`: Reset workspace to clean default state (DC power supply + hidden timer).
   - `102` — `Recuperar...`: Open saved `.txt` circuit file.
   - `103` — `Almacenar`: Save to current file (or prompt Save As if circuit is new/unsaved).
   - `104` — `Almacenar en...`: Prompt Save As and save to chosen file.
   - *(Separator)*
   - `905` — `Salir`: Trigger `WM_CLOSE` exit sequence.
2. **`Tableros`** (Add / show interactive boards):
   - `4999` — `Protoboard (breadboard)` (adds `Protoboard`, type `0`)
   - `4998` — `Interruptores` (adds `TableroDeInterruptores`, type `1`)
   - `4997` — `Pulsadores` (adds `TableroDePulsadores`, type `2`)
   - `4996` — `Leds` (adds `TableroDeLeds`, type `3`)
   - `4995` — `Leds de siete segmentos` (adds `TableroDeSieteSegmentos`, type `6`)
   - `4994` — `Temporizador` (shows singleton `TableroDeTemporizadores` at `(100, 400)`, type `5`)
3. **`Circuitos TTL`** (Spawns an unmounted TTL DIP IC at holding position `(20, 40)` — 88 total chips; full pinouts in Section 6):
   - **`Puertas básicas`** (18 chips):
     - **`And`**: `7008` (`7408  - 2 entradas (x4)`), `7011` (`7411  - 3 entradas (x3)`), `7021` (`7421  - 4 entradas (x2)`)
     - **`Nand`**: `7000` (`7400  - 2 entradas (x4)`), `7010` (`7410  - 3 entradas (x3)`), `7020` (`7420  - 4 entradas (x2)`), `7030` (`7430  - 8 entradas`), `7133` (`74133 - 13 entradas`)
     - **`Not`**: `7004` (`7404  - Not (x6)`)
     - **`Nor`**: `7002` (`7402  - 2 entradas (x4)`), `7027` (`7427  - 3 entradas(x3)`), `7260` (`74260 - 5 entradas (x2)`)
     - **`Or`**: `7032` (`7432 - 2 entradas (x4)`)
     - **`Xor`**: `7086` (`7486  - 2 entradas (x4)`), `7386` (`74386 - 2 entradas (x4)`)
     - **`And - Or - Invert`**: `7051` (`7451 - 2-ancho 2-3-entradas AND-OR-INVERT (x2)`), `7054` (`7454 - 3-2-2-3-entradas AND-OR-INVERT`), `7055` (`7455 - 2-ancho, 4-entradas AND-OR-INVERT`)
   - **`Combinacionales`** (22 chips):
     - **`Codificadores`**: `7147` (`74147 - de prioridad, 10 líneas a 4`), `7148` (`74148 - de prioridad, 8 líneas a 3`)
     - **`Descodificadores`**: `7042` (`7442  - 1 de 10 líneas (BCD a decimal)`), `7047` (`7447  - BCD a 7 Segmentos`), `7137` (`74137 - 1 de 8 líneas con latches de dirección`), `7138` (`74138 - 1 de 8 líneas`), `7139` (`74139 - 1 de 4 líneas (x2)`), `7155` (`74155 - 1 de 4 líneas (x2)`), `7247` (`74247 - BCD a 7 Segmentos`)
     - **`Multiplexores`**: `7151` (`74151 - 8 líneas a 1`), `7153` (`74153 - 4 líneas a 1 (x2)`), `7157` (`74157 - 2 líneas a 1 (x4)`), `7158` (`74158 - 2 líneas a 1 (x4)`), `7298` (`74298 - 2 líneas a 1 con registro (x4)`), `7352` (`74352 - 4 líneas a 1 (x2)`), `7398` (`74398 - 2 líneas a 1 con registro (x4)`), `7399` (`74399 - 2 líneas a 1 con registro (x4)`)
     - **`ALU`**: `7181` (`74181 - 4 bits`)
     - **`Generador de paridad`**: `7280` (`74280 - Generador/revisor de paridad par/impar de 9 bits`)
     - **`Comparador`**: `7085` (`7485 - 4 bits`)
     - **`Sumadores`**: `7083` (`7483A - 4 bits`), `7283` (`74283 - 4 bits`)
   - **`Memoria`** (1 chip):
     - `7170` (`74170 - Memoria de lectura y escritura 4 x 4`)
   - **`Secuenciales`** (47 chips):
     - **`Flip-flops`**: `7073` (`7473A  - JK flanco negativo(x2)`), `7074` (`7474A  - D  preset, clear, flanco positivo (x2)`), `7076` (`7476A  - JK preset, clear, flanco negativo (x2)`), `7107` (`74107A - JK flanco negativo (x2)`), `7109` (`74109A - JK flanco positivo (x2)`), `7112` (`74112A - JK flanco negativo (x2)`), `7113` (`74113A - JK flanco negativo (x2)`), `7114` (`74114A - JK flanco negativo (x2)`)
     - **`Registros -> con Latches`**: `7075` (`7475  - 4 latches D`), `7077` (`7477  - 4 latches D`), `7256` (`74256 - Latch direccionable de 4 bits (x2)`), `7259` (`74259 - Latch direccionable de 8 bits`), `7279` (`74279 - 4 latches con set y reset`), `7375` (`74375 - 4 latches D`)
     - **`Registros -> con Flip-flops`**: `7174` (`74174 - 6 flip-flops D`), `7175` (`74175 - 4 flip-flops D`), `7273` (`74273 - 8 flip-flops D con clear`), `7377` (`74377 - 8 flip-flops D con enable`), `7378` (`74378 - 6 flip-flops D con enable`), `7379` (`74379 - 4 flip-flops D con enable`)
     - **`Registros -> de desplazamiento`**: `7095` (`7495B  - 4 bits`), `7164` (`74164  - Entrada serie, salida paralela`), `7165` (`74165  - 8 bits, paralelo a serial`), `7166` (`74166  - Entrada paralela, salida serie`), `7194` (`74194A - bidireccional, 4 bits`), `7195` (`74195A - 4 bits, universal`)
     - **`Contadores -> Asíncronos`**: `7090` (`7490  - Divisor por 2 y 5`), `7092` (`7492  - Divisor por 2 y 6`), `7093` (`7493  - Divisor por 2 y 8`), `7196` (`74196 - Divisor entre 2 y 5`), `7197` (`74197 - Divisor entre 2 y 8`), `7290` (`74290 - Divisor entre 2 y 5`), `7293` (`74293 - Divisor entre 2 y 8`), `7390` (`74390 - Divisor entre 2 y 5 (x2)`), `7393` (`74393 - Contador binario de 4 bits (x2)`), `7490` (`74490 - Contador de décadas (x2)`)
     - **`Contadores -> Síncronos`**: `7160` (`74160A - Módulo 10, reset asíncrono`), `7161` (`74161A - Módulo 16, reset asíncrono`), `7162` (`74162A - Módulo 10, reset síncrono`), `7163` (`74163A - Módulo 16, reset síncrono`), `7168` (`74168  - Bidireccional, módulo 10`), `7169` (`74169  - Bidireccional, módulo 16`), `7190` (`74190  - Módulo 10`), `7191` (`74191  - Módulo 16`), `7192` (`74192  - Bidireccional, BCD`), `7193` (`74193  - Bidireccional, módulo 16`), `7669` (`74669  - Bidireccional, módulo 16`)
4. **`Tutoriales`**:
   - `4992` — `PLA de 4 x 8 x 4` (adds interactive `TableroPLA` at `(0, 0)`, type `8`)
5. **`Ayuda`**:
   - `300` — `Contacto..` (opens `DIALOGOAYUDA`)

### 2.3 Toolbar (`ID 800`) & Active Wire Color Swatch

Constructed in `WndProc` (`WM_CREATE`, `0x404f99..0x405103`) using `CreateToolbarEx` with bitmap strip ID `60` (`16 × 16` px icons) and 6 `TBBUTTON` entries:

| Index | Style | Command ID | Bitmap Index | Action |
| --- | --- | --- | --- | --- |
| 0 | Button | `101` | `0` | Nuevo (New circuit) |
| 1 | Button | `102` | `1` | Recuperar... (Open circuit) |
| 2 | Separator | `0` | — | Visual divider |
| 3 | Button | `103` | `2` | Almacenar (Save circuit) |
| 4 | Separator | `0` | — | Visual divider |
| 5 | Button | `120` | `3` | Choose active wire color (`Cables::Color` @ `0x403bc2`) |

- **Wire Color Indicator Swatch:** Drawn inside the client workspace (not the toolbar itself) during `Cables::Dibuja` (`0x4039ca`) as a `5 px` thick horizontal line from `(scrollX + 86, scrollY + 2)` to `(scrollX + 105, scrollY + 2)` in the currently selected wire color (positioned directly below the color-picker button regardless of scroll offset).
- **Color Picker (`Cables::Color` @ `0x403bc2`):** Opens `ChooseColorA` with `Flags = 0x1` (`CC_RGBINIT`), initialized to the current wire color (default `RGB(0, 0, 255)` / `0x00ff0000` in `Cables::C1Ev` @ `0x403876`) and a 16-entry custom color palette at `.data` `0x469000` containing grayscale ramp values `[0x010101, 0x101010, 0x202020, 0x303030, ..., 0xf0f0f0]`.

### 2.4 Status Bar (`ID 900`)

Constructed in `WndProc` (`WM_CREATE`, `0x405103..0x405175`) and resized on `WM_SIZE` (`0x406c26`):
- **4 Panes** with right-edge coordinates `[clientWidth - 210, clientWidth - 140, clientWidth - 100, -1]`.
- Panes `0`, `1`, `2`: Always empty (`""` at `0x46a18d`).
- Pane `3` (rightmost, width 100 px): Updated on every `WM_MOUSEMOVE` in `ClientWndProc` (`0x407202`) with canvas-space cursor coordinates formatted as `"(%d, %d)"` (`0x46a1be`), where `canvasX = clientX + scrollX` and `canvasY = clientY + scrollY`.

### 2.5 Scrollable Workspace Canvas (`ConstructorCliente` / `"MesaDeTrabajo"`)

- **Virtual Canvas Dimensions:** `2000 × 1500` pixels (background bitmap resource `1000`, `SCROLLINFO.nMax` = `1999` (`0x7cf`) horizontal, `1499` (`0x5db`) vertical — `ClientWndProc` `WM_SIZE` @ `0x407202`).
- **Rendering Z-Order** (`ClientWndProc` `WM_PAINT` @ `0x407202`, double-buffered via offscreen memory DC):
  1. Background canvas bitmap (`1000`, `2000 × 1500`).
  2. All boards in vector `Tablero*` order `[0..N-1]` (`Tablero::Dibuja`), skipping `TableroDeTemporizadores` when hidden.
  3. All TTL ICs (`Componentes::Dibuja` @ `0x423a04`).
  4. All wires (`Cables::Dibuja` @ `0x4039ca`) + active wire color swatch at top-left of viewport.
  5. In-progress rubber-band wire preview if currently creating/reshaping a wire.

---

## 3. Global State Machine & Interaction Modes

### 3.1 Global Application State Variables

| State Variable | Address | Initial Value | Semantics |
| --- | --- | --- | --- |
| `powerOn` | `0x46f41c` | `0` (OFF) | Master DC power switch state (`0` = OFF, `1` = ON). |
| `isModified` | `0x46f1bc` | `0` (clean) | Dirty flag; set to `1` on board add/move/delete, wire add/edit/delete, chip add/move/delete, timer show/hide. Reset to `0` on `Nuevo`, `Recuperar`, or `Almacenar`. |
| `isNewCircuit` | `0x469040` | `1` (new) | `1` until the circuit has been loaded from or saved to a file path; determines whether `Almacenar` (`103`) delegates to `GuardaCircuitoComo` or overwrites `currentFilePath` directly. |
| `currentFilePath` | `0x46f1d0` | `""` | Active file path buffer (`260` bytes / `MAX_PATH = 0x104`). |
| `activeWireColor` | inside `Cables` | `RGB(0,0,255)` | Active `COLORREF` (`0x00ff0000`) applied to newly created wires (`Cables` @ `0x403876`). |
| `timerVisible` | `TableroDeTemporizadores + 0x1c0` | `0` (hidden) | Visibility of singleton board index 1 (`0x40feca`, `0x40fed6`, `0x40fee2`). |

### 3.2 Master Power-ON Lockout Rules (`powerOn == 1`)

When the DC power supply is turned ON (`byte_46f41c == 1`), editing and destructive file/lifecycle actions are locked out (`WndProc` @ `0x404ed8`, `ClientWndProc` @ `0x407202`):

| Action | Allowed When Power ON? | Behavior When Blocked | Evidence |
| --- | --- | --- | --- |
| Toggle DC power switch | **Yes** | Toggles `powerOn` OFF, resets power rails to `'Z'`, clears LEDs/7-seg, re-runs simulation | `ClientWndProc` `0x407202`, `TableroDeFuenteDC::Conmuta` `0x40ef9c` |
| Toggle `Interruptores` switches | **Yes** | Latches switch state, transmits, runs `EjecutaFunciones()` | `ClientWndProc` `0x407202`, `TableroDeInterruptores` `0x411080` |
| Press/release `Pulsadores` buttons | **Yes** | Momentary HIGH while held, LOW on release, runs `EjecutaFunciones()` | `ClientWndProc` `0x407202`, `TableroDePulsadores` `0x40e148` |
| Click `TableroPLA` switches/fuses | **Yes** | Toggles PLA input switches or AND/OR fuses and recomputes PLA outputs | `ClientWndProc` `0x407202`, `TableroPLA::ClickIzquierdo` `0x426a7c` |
| Scroll canvas / Resize window | **Yes** | Normal scrolling and repaint | `ClientWndProc` `0x40860d..0x408772` |
| `Almacenar` (`103`) / `Almacenar en...` (`104`) | **Yes** | Saves circuit state normally | `WndProc` `0x405e9c..0x405fb5` |
| `Ayuda -> Contacto..` (`300`) | **Yes** | Opens `DIALOGOAYUDA` | `WndProc` `0x404ed8` |
| Wire color picker (`120`) | **Yes** | Opens `ChooseColorA` | `WndProc` `0x404ed8` |
| Add board (`4992..4999`) or TTL chip (`7000..7669`) from menu | **Yes** *(quirk)* | Spawns board/chip, but user cannot drag or wire it until powered OFF | `WndProc` `0x406100..0x406b38` |
| Drag any board / Drag any chip / Create or reshape wire / Right-click delete anything | **No** | Silently ignored (no dialog) | `ClientWndProc` `0x407202` checks `byte_46f41c == 0` |
| `Nuevo` (`101`) | **No** | Error MessageBox: `"Apague el módulo antes de crear un nuevo circuito."` | `WndProc` `0x405cba` |
| `Recuperar...` (`102`) | **No** | Error MessageBox: `"Apague el módulo antes de recuperar un circuito."` | `WndProc` `0x405fdd` |
| `Salir` (`905`) / Window Close (`WM_CLOSE`) | **No** | Error MessageBox: `"Apague el módulo antes de salir del programa."` | `WndProc` `0x406e92` |

### 3.3 Canvas Mouse Interaction State Machine (`ClientWndProc` @ `0x407202`)

```
[IDLE]
  ├─ LBUTTONDOWN (powerOn == 0):
  │    1. Hit-test DC Power Switch (board[0].EntradaEn)
  │         -> Toggle powerOn=1; reset all sequential chips via EstadoInicial();
  │            transmit power & board outputs; EjecutaFunciones(); repaint -> [IDLE]
  │    2. Hit-test any Chip body (Componentes::EstaEn)
  │         -> If mounted on protoboard: DesocupaComponente() + EnviaTipos();
  │            enter [DRAGGING_CHIP] (tracks offset)
  │    3. Hit-test any Board drag handle (Tablero::MarcadorEn)
  │         -> Enter [DRAGGING_BOARD]
  │    4. Hit-test any Board port (Tablero::PuertoEn) where port is unoccupied (!Ocupado)
  │         -> Snap cursor to port center (SetCursorPos); start new Cable; enter [CREATING_WIRE]
  │    5. Hit-test any existing Wire editable interior segment (Cables::EstaEn / Cable::PasaPor)
  │         -> Enter [RESHAPING_WIRE]
  │    6. Hit-test any TableroPLA switch/fuse (TableroPLA::ClickIzquierdo)
  │         -> Toggle PLA switch/fuse, recompute PLA outputs -> [IDLE]
  │
  ├─ LBUTTONDOWN (powerOn == 1):
  │    1. Hit-test DC Power Switch (board[0].EntradaEn)
  │         -> Toggle powerOn=0; transmit 'Z'; EjecutaFunciones(); repaint -> [IDLE]
  │    2. Hit-test any TableroDeInterruptores switch (EntradaEn)
  │         -> Toggle switch latch; transmit; EjecutaFunciones(); repaint -> [IDLE]
  │    3. Hit-test any TableroDePulsadores button (EntradaEn)
  │         -> Set button pressed (1); transmit; EjecutaFunciones(); repaint -> [HOLDING_PUSHBUTTON]
  │    4. Hit-test any TableroPLA switch/fuse (ClickIzquierdo)
  │         -> Toggle PLA switch/fuse; recompute PLA -> [IDLE]
  │
  ├─ RBUTTONDOWN (powerOn == 0 ONLY):
  │    1. Hit-test Chip -> If mounted: DesocupaComponente(); delete chip; isModified=1 -> [IDLE]
  │    2. Hit-test Wire editable interior segment -> DesconectaPuertos(); delete wire; isModified=1 -> [IDLE]
  │    3. Hit-test Board handle (boards[1..N-1]; board[0] DC supply is indestructible):
  │         - If !EstaLimpio() (any port occupied): MessageBox "Primero debe retirar los cables y componentes."
  │         - Else if board is index 1 (Timer): Oculta() (hides it); isModified=1
  │         - Else: erase board from vector; isModified=1
  │
  ├─ [DRAGGING_CHIP]:
  │    - MOUSEMOVE: Move chip smoothly with cursor; repaint.
  │    - LBUTTONUP: Check PuedeInsertarComponente() against all Protoboards.
  │        * Valid -> Snap to protoboard column straddling center gap, OcupaComponente(), EnviaTipos(), isModified=1.
  │        * Invalid -> Return chip to holding area (20, 40) unmounted (protoboardId = -1).
  │      -> [IDLE]
  │
  ├─ [DRAGGING_BOARD]:
  │    - MOUSEMOVE: Clamp/update board (x, y) by (dx, dy); shift attached wire endpoints via Cable::Desplaza();
  │                 if board is Protoboard, shift all mounted chips by (dx, dy); isModified=1; repaint.
  │    - LBUTTONUP -> [IDLE]
  │
  ├─ [CREATING_WIRE]:
  │    - MOUSEMOVE: Route orthogonal preview from start port to cursor (H-first or V-first locked once |dx|>4 or |dy|>4).
  │    - LBUTTONUP: Hit-test port under cursor.
  │        * Valid target port (unoccupied AND PuedeConectarPuertos(p1, p2) == true):
  │            ConectaPuertos(p1, p2), commit wire to Cables, isModified=1.
  │        * Invalid target -> Discard wire silently.
  │      -> [IDLE]
  │
  ├─ [RESHAPING_WIRE]:
  │    - MOUSEMOVE: Call Cable::Modifica() to slide/split/merge orthogonal segments; isModified=1; repaint.
  │    - LBUTTONUP -> [IDLE]
  │
  └─ [HOLDING_PUSHBUTTON]:
       - LBUTTONUP: Release button (0); transmit; EjecutaFunciones(); repaint -> [IDLE]
```

### 3.4 Unsaved-Changes Confirmation Flow (`Nuevo`, `Recuperar...`, `WM_CLOSE`/`Salir`)

Shared across `WndProc` (`0x405cba..0x406100` and `0x406e92..0x406fd0`):
1. If `powerOn == 1`: abort immediately with the corresponding power-ON error dialog (Section 9).
2. If `isModified == 1`: show `MessageBoxA` (`MB_YESNOCANCEL | MB_ICONQUESTION` `0x23`), title `"Circuito modificado"`, text `"¿Guardar los cambios del circuito?"`:
   - **`IDYES` (`6`):**
     - If `isNewCircuit == 1`: call `GuardaCircuitoComo()`. If it returns `false` (cancelled or failed), show `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) and **abort** the pending Nuevo/Open/Exit action.
     - Else (`isNewCircuit == 0`): call `GuardaCircuito()`. If it returns `false`, show `"Error en el almacenamiento del circuito."` (`0x46a124`) and **abort** the pending action.
     - If save succeeded: proceed to step 3.
   - **`IDNO` (`7`):** Discard changes and proceed to step 3.
   - **`IDCANCEL` (`2`):** Abort the pending Nuevo/Open/Exit action without changing state.
3. Execute target action:
   - `Nuevo`: `LimpiaMesa()`, `InicializaMesa()`, set `isNewCircuit = 1`, `isModified = 0`, title = `"Nuevo circuito"`, repaint.
   - `Recuperar...`: call `RecuperaCircuito()`. On success, sets `isNewCircuit = 0`, `isModified = 0`, updates title to filepath, repaints.
   - `Salir`/`WM_CLOSE`: call `DestroyWindow` -> `PostQuitMessage(0)`.

---

## 4. Inputs, Outputs, Coordinates & Edge Cases

### 4.1 Inputs
- **Mouse:** Primary interaction channel (`WM_LBUTTONDOWN`, `WM_LBUTTONUP`, `WM_MOUSEMOVE`, `WM_RBUTTONDOWN`). No double-click (`WM_LBUTTONDBLCLK`), middle-button, or mouse-wheel (`WM_MOUSEWHEEL`) handlers exist in `ClientWndProc` (`0x407202`) or `WndProc` (`0x404ed8`).
- **Scrollbars (`WM_HSCROLL` / `WM_VSCROLL` @ `0x40860d..0x408772`):**
  - `SB_LINELEFT`/`SB_LINEUP`: `-20` px (`-0x14`)
  - `SB_LINERIGHT`/`SB_LINEDOWN`: `+20` px (`+0x14`)
  - `SB_PAGELEFT`/`SB_PAGEUP`: `-100` px (`-0x64`)
  - `SB_PAGERIGHT`/`SB_PAGEDOWN`: `+100` px (`+0x64`)
  - `SB_THUMBTRACK`: direct scroll position from `SCROLLINFO.nTrackPos`
  - Clamped to `[0, max(0, canvasDim - viewportDim)]`.
- **System Timer (`WM_TIMER` ID `1`, `47 ms` period):**
  - Started in `WndProc` `WM_CREATE` (`SetTimer(hwnd, 1, 47, NULL)` @ `0x40559f`), destroyed in `WM_DESTROY`.
  - Handler (`0x406b39`): Iterates boards `[2..N-1]` calling vtable slot 0 (currently empty no-op on all shipped board types), then if `powerOn == 1` AND `TableroDeTemporizadores::EstaVisible() == true`, invokes `TableroDeTemporizadores::Conmuta()` (`0x40feee`) -> `EjecutaFunciones()` (`0x409f9a`) -> `InvalidateRect`.
- **Keyboard & CLI Arguments:**
  - **No keyboard shortcuts or accelerators** (`WM_KEYDOWN` and `WM_CHAR` are unhandled; no `RT_ACCELERATOR` resource; only Win32 menu mnemonic `Alt+C` on `&Circuitos`).
  - **Command-line arguments ignored:** `WinMain` (`0x404b40`) does not inspect `lpCmdLine`; passing a `.txt` file on the command line does not open it.

### 4.2 Outputs & Visual Feedback
- **Visual Canvas:** Boards, switches (up/down states), pushbuttons (pressed/released), red/lit LEDs, red-filled 7-segment digits, DIP ICs with silkscreen part numbers, colored chamfered orthogonal wires, PLA gate diagram with dots for intact fuses.
- **Audio / Printing / Clipboard:** None (no audio, print, or clipboard API imports in `inspect_pe_imports`).
- **Cursor Snapping:** Clicking an unoccupied port during wire creation snaps the OS pointer to the exact center of the port hole via `ClientToScreen` + `SetCursorPos` (`ClientWndProc` @ `0x407202`).

### 4.3 Edge Cases & Guards
- **Feedback Oscillation / Convergence Limit (`EjecutaFunciones` @ `0x409f9a`):** The iterative simulation loop breaks after **1000 iterations** (`0x3e8`), displays a modal alert (Section 9, #22), and leaves the circuit in the last computed state.
- **Short-Circuit & Bus-Contention Prevention (`PuedeConectarPuertos` @ `0x40a05e`):**
  - Connecting two ports that already belong to the same electrical net (`nodeA == nodeB`) is silently rejected.
  - Connecting two nets that both carry a driving type in `{'S', 'V', 'G'}` (output-to-output, Vcc-to-GND, output-to-Vcc, output-to-GND, etc.) is silently rejected.
  - The same rule applies when inserting a TTL chip (`PuedeInsertarComponente` @ `0x40a3dc`): no `'S'` output pin may land on a protoboard strip already typed `'S'`, `'V'`, or `'G'`.
- **Board Spawn Placement (`EncuentraUbicacion` @ `0x40a3a6`):** New user-added boards (except `TableroPLA`, placed at `(0, 0)`, and `TableroDeTemporizadores`, shown at `(100, 400)`) are placed at `(100, 100)`, stepping by `(+10, +10)` if another board already has its top-left origin at that exact `(x, y)`.
- **Unmounted Chip Holding Area:** Newly spawned TTL chips and chips dropped outside a valid protoboard straddle position are placed at `(20, 40)` with `protoboardId = -1` (`Componentes::Nuevo` @ `0x423190`, `ClientWndProc` @ `0x407202`).
- **DC Supply Indestructibility:** Right-click board deletion scans `boards[1..N-1]` (`ClientWndProc` @ `0x408290`), making board `0` (`TableroDeFuenteDC`) permanently non-deletable.
- **Board Deletion Occupancy Check:** Right-clicking any board handle when any port on that board has `Ocupado() == true` (wire or chip pin attached) blocks deletion with `"Primero debe retirar los cables y componentes."` (`0x4082f6`).
- **TTL Floating Inputs:** Any unconnected / high-Z (`'Z'`) input pin on a TTL chip evaluates as logic `1` (`true`) via `estado != '0'` (`Componente::CalculaFunciones` @ `0x421c42`), modeling open-input TTL pull-up behavior.
- **Unpowered Chip Output Forcing:** When a chip lacks valid Vcc (`'1'`, net type `'V'`) or GND (`'0'`, net type `'G'`), all its `'S'` outputs are forced to `'0'` (see Section 5.1 & 6.2 for the 4-chip pinout quirk).

---

## 5. Electrical Model, Simulation Engine & Boards

### 5.1 Netlist Graph (`Puerto`) & Propagation (`EjecutaFunciones`)

Each electrically connectable hole on a board is a `Puerto` object (`0x40b1f8..0x40b600`, 24 bytes each):
- **Static Strip Topology:** Every port belongs to a contiguous internal strip (`leftCount` / `rightCount` neighbors in the board's `Puerto[]` array) and has a dynamically assigned `netId` (`Nodo`), initialized from the board's `NodoBase`.
- **Dynamic Wiring:** `ConectaPuertos(p1, p2)` (`0x40a104`) merges the two electrical nets (propagating unified `netId` and winning driver type across all connected ports via wire adjacency lists). `DesconectaPuertos(p1, p2)` (`0x40a270`) removes the wire edge, resets all boards to their base `NodoBase` nets, replays all remaining wires, and re-runs `Tablero::EnviaTipos()` + `Componente::TransmiteTipos()` to recompute net types cleanly.
- **Port / Net Type Codes (ASCII bytes):**
  - `'E'` (`0x45`): Input (passive sink)
  - `'S'` (`0x53`): Driven signal output
  - `'V'` (`0x56`): +5V DC Power rail (Vcc)
  - `'G'` (`0x47`): Ground rail (GND)
  - `'F'` (`0x46`): Floating / neutral passive hole (protoboard strips, power-input pins on peripheral boards)
  - `'N'` (`0x4e`): No-connect (`NC`) chip pin
- **Logic Value Codes (ASCII bytes):** `'0'` (`0x30`, LOW), `'1'` (`0x31`, HIGH), `'Z'` (`0x5a`, High-Impedance / unpowered).
- **Simulation Cycle (`EjecutaFunciones` @ `0x409f9a`):**
  1. Repeat up to `1000` (`0x3e8`) times:
     - For every mounted `Componente`, run `CalculaFunciones()` (`0x421c42`):
       - Verifies all `'V'` pins sit on `'V'`-typed nets and all `'G'` pins sit on `'G'`-typed nets. If violated, writes `'0'` to all `'S'` outputs and skips `Funcion()`.
       - Reads each pin's logic state into `bool p[1..N]` (`p[i] = (port.Estado() != '0')`).
       - Calls chip-specific `CircuitoElectronico::Funcion(p)`.
       - Writes resulting `p[i]` back as `'1'`/`'0'` to `'S'` pins and marks `changed = true` if any output pin changed.
     - For every mounted `Componente`, call `Transmite()` (`0x421a00`) to propagate updated `'S'` pin values across their connected nets.
     - Stop early when no chip reports `HayCambio() == true`.
  2. If loop exits at `1000` iterations, show the feedback-limit alert (Section 9, #22).
- **Power-ON Reset Sequence:** When `powerOn` transitions `0 -> 1`, `Componentes::EstadoInicial()` calls every chip's `CircuitoElectronico::EstadoInicial(bool*)` (initializing flip-flop/counter/register internal state slots), then DC supply transmits Vcc=`'1'`/GND=`'0'`, then all input boards (`Interruptores`, `Pulsadores`, `Temporizadores`) transmit, then `EjecutaFunciones()` runs.

### 5.2 Board Catalog (`Tablero` Subclasses)

All 8 board types share base class `Tablero` (`0x404290`). Coordinates below are relative to the board's top-left `(x, y)` on the `2000 × 1500` canvas.

| Type ID | Class / Menu Item | Bitmap IDs (Bg / In / Out) | Ports / Nets | Drag Handle Hitbox (`MarcadorEn`, rel. `(x,y)`) | Electrical & Functional Behavior | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `0` | `Protoboard` (`4999`) | `1005` / — / — | `880` ports, `132` nets | `y ∈ (131, 143]` AND (`x ∈ (1, 12]` OR `x ∈ (863, 874]`) | 13 px hole pitch, 9×9 hole hitbox. Upper 64×5 vertical strips (rows labeled `A–E` top-to-bottom, columns `1–64`, nets `0..63`), lower 64×5 vertical strips (rows labeled `F–J`, columns `1–64`, nets `64..127`), 2 upper + 2 lower 60-hole continuous horizontal power rails (nets `128..131`). All ports type `'F'`. Hosts DIP ICs straddling the center gap (between rows `E` and `F`). Boards may visually overlap each other (no board-collision check). | `0x40bb9e`, `0x40c09c`, `0x40c574`, `0x40c632`; Manual pp. 2–3, Figs. 2–3 |
| `1` | `TableroDeInterruptores` (`4998`) | `1006` / `1003` / — | `26` ports, `10` nets | `y ∈ (32, 47]` AND (`x ∈ [0, 6]` OR `x ∈ (198, 205]`) | 8 latching toggle switches (`i = 0..7`, rocker down = closed to GND = `'0'`, rocker up = open/pulled-up = `'1'`). Switch hitbox `y ∈ (46, 74]`, `x ∈ [48+19i, 63+19i)`. Each switch drives a 3-hole `'S'` strip (`x = 52+19i`, `y = 7+13r`, `r=0..2`, hole size `9×9`). Power inputs: Vcc at `x ∈ (10,19], y ∈ (6,15]` (center `(15,11)`, port 24), GND at `x ∈ (10,19], y ∈ (64,73]` (center `(15,69)`, port 25). Outputs `'1'`/`'0'` only when Vcc=`('1','V')` and GND=`('0','G')`; else `'Z'`. | `0x410820`, `0x410d30`, `0x410f9e`, `0x410ffa`, `0x411080`; Manual p. 5, Fig. 7 |
| `2` | `TableroDePulsadores` (`4997`) | `1007` / `1003` / — | `26` ports, `10` nets | `y ∈ (32, 47]` AND (`x ∈ [0, 6]` OR `x ∈ (198, 205]`) | 8 active-HIGH momentary pushbuttons (`i = 0..7`). Identical port & power layout to `TableroDeInterruptores` (switches at `y ∈ (46, 74]`, `x ∈ [48+19i, 63+19i)`, output holes `10×10` hitbox). Outputs `'1'` only while mouse button is held down (and Vcc/GND powered); returns to `'0'` on `LBUTTONUP`. Only one pushbutton can be active at a time. | `0x40d8ec`, `0x40ddf8`, `0x40e066`, `0x40e0c2`; Manual p. 6, Fig. 9 |
| `3` | `TableroDeLeds` (`4996`) | `1008` / — / `1002` | `9` ports, `9` nets | `y ∈ [0, 5]` AND `x ∈ (97, 111]` | 8 active-HIGH common-cathode LEDs (`i = 0..7`). Input holes: `x ∈ [42+20i, 51+20i]` (center `(46+20i, 44)`), `y ∈ [40, 48]` (type `'E'`). Common GND hole (port 8, type `'F'`): `x ∈ (6,15], y ∈ (32,41]` (center `(11,37)`). LED `i` lights (draws bitmap `1002` at `(38+20i, 14)`) iff port 8 has state `'0'` AND net type `'G'` AND port `i` has state `'1'`. | `0x40ccee`, `0x40d03c`, `0x40d1ce`, `0x40d216`, `0x40d27e`; Manual p. 5, Figs. 7–8 |
| `4` | `TableroDeFuenteDC` (fixed board `0`) | `1009` / `1004` / `1002` | `8` ports, `2` nets | `x ∈ (0, 9]` AND `y ∈ (51, 68]` | Initial position `(10, 175)`. Models a 5 V DC power supply. Power switch hitbox `x ∈ (23, 38], y ∈ (61, 89]` (draws `1004` at `(24, 62)` and power LED `1002` at `(23, 35)` when ON). Ports `0..3`: Vcc (`'V'`, net `0`, 4 vertical red-bordered holes at `x=57`, `y=10+13r`). Ports `4..7`: GND (`'G'`, net `1`, 4 vertical black-bordered holes at `x=57`, `y=70+13r`). When ON transmits Vcc=`'1'`, GND=`'0'`; when OFF transmits `'Z'`. Cannot be deleted. | `0x40e904`, `0x40ed28`, `0x40ef0c`, `0x40ef54`, `0x40efb4`, `0x40f1c8`; Manual p. 5, Fig. 6 |
| `5` | `TableroDeTemporizadores` (fixed board `1`) | `1010` / — / — | `14` ports, `6` nets | `y ∈ (32, 47]` AND (`x ∈ [0, 6]` OR `x ∈ (198, 205]`) | Singleton clock board (only one per circuit). Initially hidden at `(80, 400)`; menu `4994` shows it at `(100, 400)`; right-click handle hides it instead of deleting. 4 clock channels (`c = 0..3`, silkscreen labeled `10 Hz`, `5 Hz`, `2 Hz`, `1 Hz` left-to-right), each with 3 tied `'S'` holes (`x = 55+38c`, `y = 7+13r`, `r=0..2`, `9×9` hitbox) + Vcc (`(15,11)`, port 12) & GND (`(15,69)`, port 13). On each 47 ms tick (when visible, power ON, Vcc=`('1','V')`, GND=`('0','G')`), increments tick counter `t` mod 20 (`0..19` wrapping `19 -> 0`): Ch0 toggles every 1 tick (`~10.64 Hz`), Ch1 when `t % 2 == 0` (`~5.32 Hz`), Ch2 when `t % 5 == 0` (`~2.13 Hz`), Ch3 when `t % 10 == 0` (`~1.06 Hz`). | `0x40f7a4`, `0x40fbe8`, `0x40fe6e`, `0x40feee`, `0x41010e`; Manual p. 7, Fig. 11 |
| `6` | `TableroDeSieteSegmentos` (`4995`) | `1012` / — / — | `33` ports, `33` nets | `y ∈ [0, 6]` AND `x ∈ (231, 246]` | 4 active-LOW common-anode 7-segment + decimal-point displays (`32` `'E'` segment inputs + 1 common `VCC` `'F'` port). Segment ports `i = 0..31` run left-to-right in repeating order `a, b, c, d, e, f, g, p` (4 digits × 8), pitch `13 px`, hitbox `x ∈ [33+13i, 42+13i]`, `y ∈ [119, 127]` (snap center `(37+13i, 123)`). Common `VCC` (port 32): hitbox `x ∈ (11, 20]`, `y ∈ (22, 31]` (snap center `(16, 27)`). Segment lights iff port 32 has state `'1'` AND net type `'V'` AND segment port has state `'0'`. Rendered by GDI `FloodFill` with solid bright red brush (`RGB(255, 0, 0)`) inside each segment polygon on bitmap `1012`. | `0x42504a`, `0x4258a4`, `0x425a2c`, `0x425a7a`, `0x425ae2`; Manual p. 6, Fig. 10 |
| `8` | `TableroPLA` (`4992`) | Drawn via GDI + bitmaps `2400..2406` | `0` ports, `0` nets | `x ∈ [0, 15]` AND `y ∈ [0, 15]` (top-left circle) | Standalone `550 × 570` px (`0x226 × 0x23a`) interactive 4×8×4 PLA tutorial; completely decoupled from DC power and wires. 4 toggle switches `A, B, C, D` (at `x = 37 + 50k`, `y = 500`) feed 8 vertical true/complement lines (`A, !A, B, !B, C, !C, D, !D`) into an `8 × 8` programmable AND plane (8 horizontal product terms `P0..P7`) into a `4 × 8` programmable OR plane driving 4 output LEDs `W, X, Y, Z` (at `x = 335 + 50k`, `y = 510`). Clicking any fuse intersection within `dx² + dy² ≤ 24` (`0x18`) toggles that fuse (`0`/`1`, drawn as 9×9 filled dot when intact). **Boolean equations:** `P[j] = AND_{i=0..7} (fuseAND[i][j] ? line[i] : 1)`; `Out[k] = OR_{j=0..7} (fuseOR[k][j] AND P[j])`. **Not saved to `.txt` files** (switches/fuses reset on reload). | `0x4261da`, `0x426a7c`, `0x426e1e`, `0x427060`, `0x4277be`, `0x4279e0`; Manual p. 14, Fig. 20 |

*(Note: Board type ID `7` is unused in the shipped executable. Exact outer pixel dimensions of bitmap-backed boards `0..6` are read at runtime via `GetObjectA` on bitmaps `1005..1012` at `WndProc` `0x4051cc..0x405500` and are recorded as `UNKNOWN` in Section 11.)*

### 5.3 Wire Geometry & Editing (`Cable` / `Cables`)

- **Data Model (`Cable` @ `0x401438`):** 6 orthogonal vertices `V0..V5` (forming 5 segments), `color` (`COLORREF`, default `RGB(0,0,255)`), `width` (`int`, default `5` px), and endpoint board IDs `(boardIdA, boardIdB)`.
- **Rendering (`Cable::Dibuja` @ `0x401820`, `Cable::Redondea` @ `0x402542`):**
  - Each corner between perpendicular segments is chamfered by `3 px` (`Cable::Redondea`).
  - Drawn in two passes: a `5 px` black outer stroke (`RGB(0,0,0)`) followed by a `3 px` inner stroke in the wire's `color`.
- **Interactive Creation:** Starts at `V0 = portCenter`. Once cursor moves `> 4 px` in X or Y, locks initial departure orientation (horizontal-first vs vertical-first) and routes orthogonal polyline to cursor.
- **Interactive Reshaping & Deletion (`Cable::PasaPor` @ `0x401e6a`, `Cable::Modifica` @ `0x4021b6`, Manual p. 4 Fig. 5):** Of the 5 orthogonal segments (`V0-V1` through `V4-V5`), **only the 3 interior segments (`V1-V2`, `V2-V3`, `V3-V4`) are hit-tested as editable/deletable**. Left-dragging an interior segment translates it perpendicular to its axis, dynamically inserting or collapsing orthogonal bends among the 6 vertices while keeping `V0` and `V5` anchored; right-clicking an interior segment deletes the wire. The two outer endpoint segments (`V0-V1`, `V4-V5`) cannot be dragged or right-clicked.
- **Immutable Wire Color (Manual p. 4):** A wire's color is fixed at creation time and cannot be changed afterward.
- **Board Movement Tracking (`Cable::Desplaza` @ `0x401c26`):** Moving a board shifts `V0` (and adjusts `V1`) for wires whose `boardIdA == movedBoardId`, and shifts `V5` (and adjusts `V4`) for wires whose `boardIdB == movedBoardId`.

---

## 6. TTL 74xx Integrated Circuit Catalog (88 Chips)

### 6.1 Common DIP Package & Placement Rules

- **Sprites & Transparency (`Componentes::ImagenesDeChip` @ `0x42243c`, `Componente::Dibuja` @ `0x42183a`):**
  - 5 DIP package bitmap pairs `(sprite, mask)` exist in `.rsrc`: 14-pin (`2001/2002`), 16-pin (`2003/2004`), 18-pin (`2005/2006` — unused by any shipped chip), 20-pin (`2007/2008`), 24-pin (`2009/2010`).
  - Rendered with monochrome mask transparency (`SRCAND` `0x8800c6` + `SRCPAINT` `0xee0086`).
  - Silkscreen text drawn at `(chipX + 24, chipY + 15)` in gray (`RGB(127, 127, 127)`): format `"74LS0%d"` (`0x46a900`) if `menuId <= 7009` (passing `menuId - 7000`), else `"74LS%d"` (`0x46a908`, passing `menuId - 7000`).
- **Protoboard Insertion Constraints (`PuedeInsertarComponente` @ `0x40a3dc`, `OcupaComponente` @ `0x40a6aa`):**
  - Can ONLY be mounted on a `Protoboard` (type `0`).
  - Must straddle the central DIP channel: top row of pins (pins `N` down to `N/2 + 1`, left-to-right) lands on upper vertical strips (row 4, closest to center gap), and bottom row of pins (pins `1` to `N/2`, left-to-right) lands on lower vertical strips (row 0, closest to center gap), with starting column `col ∈ [0, 64 - N/2]`.
  - All `N` target holes must be unoccupied (`!Ocupado`), and no `'S'` output pin may land on a strip whose current net type is `'S'`, `'V'`, or `'G'`.
- **Dead / Unreachable Legacy Code:** `Componentes::C1Ev` (`0x42293a`) attempts to load bitmaps `2101..2110` (`0x835..0x83e`, **absent** from `.rsrc`), and `Componentes::Nuevo` (`0x423190`) contains a switch jump table for IDs `4001..4052` (presumably CMOS 4000-series placeholders, **absent** from `MENU 50`). Clean-room clones do not need to expose `4001..4052`.

### 6.2 Verified Binary Quirks Across the 88 Chips

1. **Missing `'V'`/`'G'` Pinout Tags on 4 Chips (`chips_report.txt`):**
   - `Chip7483A` (`7083`, `0x4144be`): pinout `' ESEEESEESEEEESSE'` (pin 5 Vcc and pin 12 GND marked `'E'` instead of `'V'`/`'G'`).
   - `Chip74164` (`7164`, `0x4190ee`): pinout `' EESSSSEEESSSSE'` (pin 7 GND and pin 14 Vcc marked `'E'`).
   - `Chip74166` (`7166`, `0x419734`): pinout `' EEEEEEEEEEEESEEE'` (pin 8 GND and pin 16 Vcc marked `'E'`).
   - `Chip74191` (`7191`, `0x41b684`): pinout `' ESSEESSEEEESSEEE'` (pin 8 GND and pin 16 Vcc marked `'E'`).
   - **Observable effect:** Because `Componente::CalculaFunciones` (`0x421c42`) only checks net-type `'V'`/`'G'` for pins tagged `'V'`/`'G'`, these 4 chips bypass the net-type rail check and will operate even if powered from logic-level outputs `'1'`/`'0'` rather than dedicated Vcc/GND rails (their `Funcion()` bodies still verify logic `p[gnd] == 0 && p[vcc] == 1`).
2. **`Chip7447` vs `Chip74247` & Bidirectional Pin Policy (`0x412e8c` vs `0x41ccf6`, Manual p. 8):**
   - Models are strictly ideal digital logic (no physical timing, open-collector, tri-state high-Z outputs, or bidirectional I/O pins); per Manual p. 8, any chip with a real-world bidirectional pin models that pin strictly as output-only (`'S'`).
   - `Chip7447` renders digits `6` and `9` without top/bottom tails (segment `a` active for `{0,2,3,5,7,8,9}`) and tags bidirectional pin 4 (`BI/RBO`) as `'S'`.
   - `Chip74247` renders digits `6` and `9` **with** tails (segment `a` active for `{0,2,3,5,6,7,8,9,13}`) and tags pin 4 as `'E'`.
3. **Custom Power-ON `EstadoInicial(bool* s)` Overrides (18 overrides; 17 active + 1 no-op):**
   - `7473` (`0x4137de`): sets `s[8]=0, s[9]=1, s[12]=1, s[13]=0` (initializes dual JK flip-flops `Q=0, !Q=1`).
   - `7475` (`0x413da0`): empty no-op override.
   - `7490` (`0x414b80`), `7492` (`0x414e2a`), `7493` (`0x41509a`): clears internal previous-clock slots `s[15]=0, s[16]=0`.
   - `7495` (`0x41530a`): clears `s[15]=0`.
   - `74160` (`0x418320`), `74161` (`0x4186d8`), `74162` (`0x418a24`), `74163` (`0x418ddc`), `74168` (`0x419b0a`), `74169` (`0x419f8c`), `74195` (`0x41c4c6`): clears `s[17]=0` (previous clock edge tracker).
   - `74165` (`0x41945a`): clears `s[17..25]=0` (clock tracker + 8 internal shift stages).
   - `74170` (`0x41a31c`): clears `s[17..32]=0` (all 16 bits of the 4×4 register file).
   - `74190` (`0x41b27e`), `74191` (`0x41b6c0`), `74194` (`0x41c210`): sets `s[17]=1`.
   - All other 70 chips inherit base `CircuitoElectronico::EstadoInicial` (`0x4116a2`, no-op).

### 6.3 Complete 88-Chip Reference Table

Pinout strings below are **1-indexed** (character 1 = Pin 1 .. character `N` = Pin `N`; the leading space at index 0 in the binary string is omitted for readability). Evidence: `Componentes::Nuevo` jump table @ `0x422010`, individual constructors & `Funcion` VAs extracted from `disasm.txt`.

| Menu ID | Part | Class | Pins | Pinout (Pin 1..N) | Eval VA | Custom Reset VA |
| --- | --- | --- | --- | --- | --- | --- |
| `7000` | 74LS00 | `Chip7400` | 14 | `EESEESGSEESEEV` | `0x411720` | — |
| `7002` | 74LS02 | `Chip7402` | 14 | `SEESEEGEESEESV` | `0x41192e` | — |
| `7004` | 74LS04 | `Chip7404` | 14 | `ESESESGSESESEV` | `0x411b36` | — |
| `7008` | 74LS08 | `Chip7408` | 14 | `EESEESGSEESEEV` | `0x411d3e` | — |
| `7010` | 74LS10 | `Chip7410` | 14 | `EEEEESGSEEESEV` | `0x411f14` | — |
| `7011` | 74LS11 | `Chip7411` | 14 | `EEEEESGSEEESEV` | `0x4120e8` | — |
| `7020` | 74LS20 | `Chip7420` | 14 | `EENEESGSEENEEV` | `0x4122bc` | — |
| `7021` | 74LS21 | `Chip7421` | 14 | `EENEESGSEENEEV` | `0x412446` | — |
| `7027` | 74LS27 | `Chip7427` | 14 | `EEEEESGSEEESEV` | `0x4125d0` | — |
| `7030` | 74LS30 | `Chip7430` | 14 | `EEEEEEGSNNEENV` | `0x4127a4` | — |
| `7032` | 74LS32 | `Chip7432` | 14 | `EESEESGSEESEEV` | `0x4128e0` | — |
| `7042` | 74LS42 | `Chip7442` | 16 | `SSSSSSSGSSSEEEEV` | `0x412af6` | — |
| `7047` | 74LS47 | `Chip7447` | 16 | `EEESEEEGSSSSSSSV` | `0x412e8c` | — |
| `7051` | 74LS51 | `Chip7451` | 14 | `EEEEESGSEEEEEV` | `0x4133a8` | — |
| `7054` | 74LS54 | `Chip7454` | 14 | `EEEEESGNEEEEEV` | `0x413548` | — |
| `7055` | 74LS55 | `Chip7455` | 14 | `EEEENNGSNEEEEV` | `0x4136a2` | — |
| `7073` | 74LS73A | `Chip7473` | 14 | `EEEVEEESSEGSSE` | `0x413808` | `0x4137de` |
| `7074` | 74LS74A | `Chip7474` | 14 | `EEEESSGSSEEEEV` | `0x413ad4` | — |
| `7075` | 74LS75 | `Chip7475` | 16 | `SEEEVEESSSSGESSS` | `0x413da6` | `0x413da0` (no-op) |
| `7076` | 74LS76A | `Chip7476A` | 16 | `EEEEVEEEESSEGSSE` | `0x41403c` | — |
| `7077` | 74LS77 | `Chip7477` | 14 | `EEEVEENSSNGESS` | `0x41435a` | — |
| `7083` | 74LS83A | `Chip7483A` | 16 | `ESEEESEESEEEESSE` *(quirk)* | `0x4144fa` | — |
| `7085` | 74LS85 | `Chip7485` | 16 | `EEEESSSGEEEEEEEV` | `0x414774` | — |
| `7086` | 74LS86 | `Chip7486` | 14 | `EESEESGSEESEEV` | `0x4149ba` | — |
| `7090` | 74LS90 | `Chip7490` | 14 | `EEENVEESSGSSNE` | `0x414b98` | `0x414b80` |
| `7092` | 74LS92 | `Chip7492` | 14 | `ENNNVEESSGSSNE` | `0x414e42` | `0x414e2a` |
| `7093` | 74LS93 | `Chip7493` | 14 | `EEENVNNSSGSSNE` | `0x4150b2` | `0x41509a` |
| `7095` | 74LS95B | `Chip7495` | 14 | `EEEEEEGEESSSSV` | `0x415318` | `0x41530a` |
| `7107` | 74LS107A | `Chip74107` | 14 | `ESSESSGEEEEEEV` | `0x415564` | — |
| `7109` | 74LS109A | `Chip74109` | 16 | `EEEEESSGSSEEEEEV` | `0x41582a` | — |
| `7112` | 74LS112A | `Chip74112` | 16 | `EEEESSSGSEEEEEEV` | `0x415bb0` | — |
| `7113` | 74LS113A | `Chip74113` | 14 | `EEEESSGSSEEEEV` | `0x415f38` | — |
| `7114` | 74LS114A | `Chip74114` | 14 | `EEEESSGSSEEEEV` | `0x416204` | — |
| `7133` | 74LS133 | `Chip74133` | 16 | `EEEEEEEGSEEEEEEV` | `0x416574` | — |
| `7137` | 74LS137 | `Chip74137` | 16 | `EEEEEESGSSSSSSSV` | `0x4166f4` | — |
| `7138` | 74LS138 | `Chip74138` | 16 | `EEEEEESGSSSSSSSV` | `0x416a68` | — |
| `7139` | 74LS139 | `Chip74139` | 16 | `EEESSSSGSSSSEEEV` | `0x416d84` | — |
| `7147` | 74LS147 | `Chip74147` | 16 | `EEEEESSGSEEEESNV` | `0x41710e` | — |
| `7148` | 74LS148 | `Chip74148` | 16 | `EEEEESSGSEEEESSV` | `0x41737a` | — |
| `7151` | 74LS151 | `Chip74151` | 16 | `EEEESSEGEEEEEEEV` | `0x417626` | — |
| `7153` | 74LS153 | `Chip74153` | 16 | `EEEEEESGSEEEEEEV` | `0x4178e4` | — |
| `7155` | 74LS155 | `Chip74155` | 16 | `EEESSSSGSSSSEEEV` | `0x417b5c` | — |
| `7157` | 74LS157 | `Chip74157` | 16 | `EEESEESGSEESEEEV` | `0x417f04` | — |
| `7158` | 74LS158 | `Chip74158` | 16 | `EEESEESGSEESEEEV` | `0x4180f4` | — |
| `7160` | 74LS160A | `Chip74160` | 16 | `EEEEEEEGEESSSSSV` | `0x41832e` | `0x418320` |
| `7161` | 74LS161A | `Chip74161` | 16 | `EEEEEEEGEESSSSSV` | `0x4186e6` | `0x4186d8` |
| `7162` | 74LS162A | `Chip74162` | 16 | `EEEEEEEGEESSSSSV` | `0x418a32` | `0x418a24` |
| `7163` | 74LS163A | `Chip74163` | 16 | `EEEEEEEGEESSSSSV` | `0x418dea` | `0x418ddc` |
| `7164` | 74LS164 | `Chip74164` | 14 | `EESSSSEEESSSSE` *(quirk)* | `0x41912a` | — |
| `7165` | 74LS165 | `Chip74165` | 16 | `EEEEEESGSEEEEEEV` | `0x4194c8` | `0x41945a` |
| `7166` | 74LS166 | `Chip74166` | 16 | `EEEEEEEEEEEESEEE` *(quirk)* | `0x419770` | — |
| `7168` | 74LS168 | `Chip74168` | 16 | `EEEEEEEGEESSSSSV` | `0x419b18` | `0x419b0a` |
| `7169` | 74LS169 | `Chip74169` | 16 | `EEEEEEEGEESSSSSV` | `0x419f9a` | `0x419f8c` |
| `7170` | 74LS170 | `Chip74170` | 16 | `EEEEESSGSSEEEEEV` | `0x41a344` | `0x41a31c` |
| `7174` | 74LS174 | `Chip74174` | 16 | `ESEESESGESESEESV` | `0x41a576` | — |
| `7175` | 74LS175 | `Chip74175` | 16 | `ESSEESSGESSEESSV` | `0x41a7f0` | — |
| `7181` | 74LS181 | `Chip74181` | 24 | `EEEEEEEESSSGSSSSSEEEEEEV` | `0x41aace` | — |
| `7190` | 74LS190 | `Chip74190` | 16 | `ESSEESSGEEESSEEV` | `0x41b28c` | `0x41b27e` |
| `7191` | 74LS191 | `Chip74191` | 16 | `ESSEESSEEEESSEEE` *(quirk)* | `0x41b6ce` | `0x41b6c0` |
| `7192` | 74LS192 | `Chip74192` | 16 | `ESSEESSGEEESSEEV` | `0x41ba0e` | — |
| `7193` | 74LS193 | `Chip74193` | 16 | `ESSEESSGEEESSEEV` | `0x41be40` | — |
| `7194` | 74LS194A | `Chip74194` | 16 | `EEEEEEEGEEESSSSV` | `0x41c21e` | `0x41c210` |
| `7195` | 74LS195A | `Chip74195` | 16 | `EEEEEEEGEESSSSSV` | `0x41c4d4` | `0x41c4c6` |
| `7196` | 74LS196 | `Chip74196` | 14 | `ESEESEGESEESEV` | `0x41c7c6` | — |
| `7197` | 74LS197 | `Chip74197` | 14 | `ESEESEGESEESEV` | `0x41ca5e` | — |
| `7247` | 74LS247 | `Chip74247` | 16 | `EEEEEEEGSSSSSSSV` | `0x41ccf6` | — |
| `7256` | 74LS256 | `Chip74256` | 16 | `EEESSSSGSSSSEEEV` | `0x41d20a` | — |
| `7259` | 74LS259 | `Chip74259` | 16 | `EEESSSSGSSSSEEEV` | `0x41d7dc` | — |
| `7260` | 74LS260 | `Chip74260` | 14 | `EEEESSGEEEEEEV` | `0x41de26` | — |
| `7273` | 74LS273 | `Chip74273` | 20 | `ESEESSEESGESEESSEESV` | `0x41dfc6` | — |
| `7279` | 74LS279 | `Chip74279` | 16 | `EEESEESGSEEESEEV` | `0x41e2d8` | — |
| `7280` | 74LS280 | `Chip74280` | 14 | `EENESSGEEEEEEV` | `0x41e4e4` | — |
| `7283` | 74LS283 | `Chip74283` | 16 | `SEESEEEGSSEESEEV` | `0x41e6aa` | — |
| `7290` | 74LS290 | `Chip74290` | 14 | `ENESSNGSSEEEEV` | `0x41e920` | — |
| `7293` | 74LS293 | `Chip74293` | 14 | `NNNSSNGSSEEEEV` | `0x41eba4` | — |
| `7298` | 74LS298 | `Chip74298` | 16 | `EEEEEEEGEEESSSSV` | `0x41edfa` | — |
| `7352` | 74LS352 | `Chip74352` | 16 | `EEEEEESGSEEEEEEV` | `0x41f014` | — |
| `7375` | 74LS375 | `Chip74375` | 16 | `ESSESSEGESSESSEV` | `0x41f28c` | — |
| `7377` | 74LS377 | `Chip74377` | 20 | `ESEESSEESGESEESSEESV` | `0x41f528` | — |
| `7378` | 74LS378 | `Chip74378` | 16 | `ESEESESGESESEESV` | `0x41f7e4` | — |
| `7379` | 74LS379 | `Chip74379` | 16 | `ESSEESSGESSEESSV` | `0x41fa26` | — |
| `7386` | 74LS386 | `Chip74386` | 14 | `EESSEEGEESSEEV` | `0x41fcde` | — |
| `7390` | 74LS390 | `Chip74390` | 16 | `EESESSSGSSSESEEV` | `0x41fea4` | — |
| `7393` | 74LS393 | `Chip74393` | 14 | `EESSSSGSSSSEEV` | `0x42028c` | — |
| `7398` | 74LS398 | `Chip74398` | 20 | `ESSEEEESSGESSEEEESSV` | `0x420640` | — |
| `7399` | 74LS399 | `Chip74399` | 16 | `ESEEEESGESEEEESV` | `0x420946` | — |
| `7490` | 74LS490 | `Chip74490` | 16 | `EESESSSGSSSESEEV` | `0x420b58` | — |
| `7669` | 74LS669 | `Chip74669` | 16 | `EEEEEEEGEESSSSSV` | `0x420f38` | — |

*(Note on chip logic verification: Standard 74LS datasheet behavior applies to these 88 parts; exact pinout strings, power-on resets, and the `7447`/`74247` + 4-chip pin-tag quirks above are verified directly from binary disassembly. Exhaustive line-by-line truth-table verification of every single one of the 88 `Funcion()` bodies for undocumented bugs is marked `UNKNOWN` in Section 11.)*

---

## 7. File Formats & Network Protocols

### 7.1 Circuit File Format (`.txt`, Version `0.9.7`)

Plain ASCII whitespace-delimited text written via C++ `std::ofstream` (`ios::out | ios::trunc` = `0x10 | 0x20`) in `GuardaCircuito` (`0x409a2e`) and parsed via `std::ifstream` (`ios::in` = `0x08`) in `RecuperaCircuito` (`0x40888a`).

#### Exact Grammar

```text
Version 0.9.7
<board_count>
 <type> <x> <y> <width> <height> <nodo_base> <board_id>
... (board_count lines total)
 <timer_visible>
<wire_count>
 <color_ulong> <width_int> <x0> <y0> <x1> <y1> <x2> <y2> <x3> <y3> <x4> <y4> <x5> <y5> 0 <board_id_A> 0 <board_id_B>
... (wire_count lines total)
<chip_count>
 <menu_id> <has_label> <num_pins> <x> <y> <pin_offset_x> <pin_offset_y> <cell_center_x> <cell_center_y> <protoboard_id>
... (chip_count lines total)
```

#### Field-by-Field Specification & Evidence

1. **Header (`0x409b36`, `0x408a25`):**
   - Writer emits literal `"Version 0.9.7"` (`0x46a3ae`) + newline.
   - Loader reads two whitespace-separated tokens (`tok1`, `tok2`) and validates `strcmp(tok2, "0.9.7") == 0` (`0x46a2c5`). Any mismatch aborts load with `"El programa solo abre archivos de la versión 0.9.7"` (`0x46a2e0`). (`tok1` is ignored.)
2. **Boards Section (`Tablero::operator<<` @ `0x409dcc`, `operator>>` @ `0x409efc`):**
   - `<board_count>`: unsigned integer (`boards.size()`, always `>= 2` since board `0` = DC Supply and board `1` = Timer).
   - Each board emits 7 signed integers separated by spaces:
     - `<type>` (`+0x30`): `0`=Protoboard, `1`=Interruptores, `2`=Pulsadores, `3`=Leds, `4`=FuenteDC, `5`=Temporizadores, `6`=SieteSegmentos, `8`=PLA.
     - `<x>` (`+0x14`), `<y>` (`+0x18`): canvas coordinates.
     - `<width>` (`+0x28`), `<height>` (`+0x2c`): board dimensions in pixels.
     - `<nodo_base>` (`+0x24`): starting net ID allocated to this board.
     - `<board_id>` (`+0x04`): unique board identifier referenced by wires and chips.
   - **Important:** `TableroPLA` fuse matrices and input switch positions are **not** serialized; reloading a file containing a PLA restores an empty/default PLA at its saved `(x, y)`.
3. **Timer Visibility (`0x409bda`):**
   - Single integer (`0` = hidden, `1` = visible) for `TableroDeTemporizadores::EstaVisible()`.
4. **Wires Section (`Cable::operator<<` @ `0x403dbe`, `operator>>` @ `0x404076`):**
   - `<wire_count>`: unsigned integer.
   - Each wire emits 18 tokens:
     - `<color_ulong>` (`+0x48`): Win32 `COLORREF` (`0x00BBGGRR` as unsigned decimal integer; e.g., blue = `16711680`).
     - `<width_int>` (`+0x44`): stroke thickness in pixels (default `5`).
     - `<x0> <y0> .. <x5> <y5>` (`+0x04..+0x2c`): 6 polyline vertex coordinates (12 signed ints).
     - `0 <board_id_A> 0 <board_id_B>` (`+0x54`, `+0x58`): **Format quirk:** writer literally emits a `0` before `<board_id_A>` and a `0` before `<board_id_B>`, and `operator>>` reads into `+0x54` twice and `+0x58` twice (discarding the leading `0`s). Clean-room parsers/writers must preserve these two `0` tokens for file compatibility.
   - On load, `RecuperaCircuito` resolves endpoint ports via `board[idA]->PuertoEn(x0, y0)` and `board[idB]->PuertoEn(x5, y5)` and calls `ConectaPuertos()`.
5. **Chips Section (`Componente::operator<<` @ `0x423d32`, `operator>>` @ `0x423ece`):**
   - `<chip_count>`: unsigned integer.
   - Each chip emits 10 tokens:
     - `<menu_id>` (`+0x24`, `long`): TTL menu ID (`7000..7669`).
     - `<has_label>` (`+0x2a`, `bool` `0`/`1`): whether silkscreen part label is drawn (`Componente::Etiqueta` @ `0x42180c`).
     - `<num_pins>` (`+0x14`, `int`): `14`, `16`, `20`, or `24`.
     - `<x>`, `<y>` (`+0x2c`, `+0x30`, `long`): top-left canvas position.
     - `<pin_offset_x>`, `<pin_offset_y>` (`+0x34`, `+0x38`, `long`): `Desplazamiento` (`0x421746`).
     - `<cell_center_x>`, `<cell_center_y>` (`+0x3c`, `+0x40`, `long`): `CentroDeCasilla` (`0x42176c`).
     - `<protoboard_id>` (`+0x10`, `int`): board ID of host `Protoboard`, or `-1` if unmounted.
   - On load, `RecuperaCircuito` recreates the chip via `Componentes::Nuevo(menu_id)`, restores its geometry, and if `protoboard_id != -1` mounts it onto the matching `Protoboard` via `OcupaComponente()`.

### 7.2 File Dialog Configuration

| Dialog | Function | Filter String | Default Ext | Win32 Flags | Max Path |
| --- | --- | --- | --- | --- | --- |
| Open (`Recuperar...`) | `RecuperaCircuito` (`0x40888a`) | `"Archivos de circuitos (*.txt)\0*.txt\0Todos los archivos (*.*)\0*.*\0\0"` (`0x46a228`) | `"txt"` (`0x46a26b`) | `0x81004` (`OFN_EXPLORER \| OFN_FILEMUSTEXIST \| OFN_HIDEREADONLY`) | `260` (`0x104`) |
| Save As (`Almacenar en...`) | `GuardaCircuitoComo` (`0x409968`) | `"Archivos conocidos (*.txt)\0*.txt\0Todos los archivos (*.*)\0*.*\0\0"` (`0x46a314`) | `"txt"` (`0x46a26b`) | `0x80806` (`OFN_EXPLORER \| OFN_PATHMUSTEXIST \| OFN_HIDEREADONLY \| OFN_OVERWRITEPROMPT`) | `260` (`0x104`) |

### 7.3 Network Protocols

- **Confirmed: NONE.** `inspect_pe_imports` (`ev_0d7bf925...`) confirms zero imports from `WS2_32.dll`, `WSOCK32.dll`, `WININET.dll`, `WINHTTP.dll`, `URLMON.dll`, or any IPC/RPC networking libraries. The URL/emails in `DIALOGOAYUDA` are non-clickable static text labels.

---

## 8. Settings & Persistence Layout

- **Cross-Session Persistence:** **Confirmed: NONE.**
  - Zero Registry API imports (`ADVAPI32.dll` is not imported).
  - Zero INI, `.cfg`, `.json`, environment-variable, or user-profile directory reads/writes (`GetPrivateProfile*`, `SHGetFolderPath*`, `getenv` are not imported).
  - The only filesystem I/O in the entire binary is user-initiated `.txt` circuit load/save (`std::ifstream` / `std::ofstream`).
- **Per-Session Ephemeral Defaults (reset on every launch):**
  - Main window: `(0, 0)`, `1024 × 740` px.
  - Active wire color: Blue (`RGB(0, 0, 255)` / `COLORREF 0x00ff0000`).
  - Color picker 16 custom swatches: Grayscale ramp `[0x010101, 0x101010, ..., 0xf0f0f0]` (`.data` `0x469000`); edits made in `ChooseColorA` persist only for the current process lifetime.
  - Initial workspace (`InicializaMesa` @ `0x40ac28`): DC Power Supply (`TableroDeFuenteDC`, ID `0`, `NodoBase 0`) at `(10, 175)` with power OFF; hidden Timer (`TableroDeTemporizadores`, ID `1`, `NodoBase 2`) at `(80, 400)`.

---

## 9. Error Behaviors & Exhaustive Dialog Catalog

Every user-visible `MessageBoxA` call site in the executable (`disasm.txt`, verified across all 22 call sites):

| # | Call VA | Function | Win32 Flags (Icon / Buttons) | Title (`.rdata` VA) | Exact Message Text (`.rdata` VA) | Trigger Condition & Recovery |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `0x405cba` | `WndProc` | `0x10` (`MB_OK \| MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Apague el módulo antes de crear un nuevo circuito."` (`0x46a08c`) | `Nuevo` (`101`) while `powerOn == 1`. Aborts `Nuevo`. |
| 2 | `0x405d27` | `WndProc` | `0x23` (`MB_YESNOCANCEL \| MB_ICONQUESTION`) | `"Circuito modificado"` (`0x46a0bf`) | `"¿Guardar los cambios del circuito?"` (`0x46a0d4`) | `Nuevo` (`101`) while `isModified == 1`. Yes saves, No discards, Cancel aborts. |
| 3 | `0x405d9f` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) | User chose Yes on #2 for new circuit, and `GuardaCircuitoComo()` returned `false`. Aborts `Nuevo`. |
| 4 | `0x405df9` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en el almacenamiento del circuito."` (`0x46a124`) | User chose Yes on #2 for existing circuit, and `GuardaCircuito()` returned `false`. Aborts `Nuevo`. |
| 5 | `0x405ed7` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) | `Almacenar` (`103`) on unsaved circuit when `GuardaCircuitoComo()` fails/cancels. |
| 6 | `0x405f3e` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en el almacenamiento del circuito."` (`0x46a124`) | `Almacenar` (`103`) on existing circuit when `GuardaCircuito()` fails. |
| 7 | `0x405f9f` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) | `Almacenar en...` (`104`) when `GuardaCircuitoComo()` fails/cancels. |
| 8 | `0x405fdd` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Apague el módulo antes de recuperar un circuito."` (`0x46a15c`) | `Recuperar...` (`102`) while `powerOn == 1`. Aborts Open. |
| 9 | `0x406029` | `WndProc` | `0x23` (`MB_YESNOCANCEL \| MB_ICONQUESTION`) | `"Circuito modificado"` (`0x46a0bf`) | `"¿Guardar los cambios del circuito?"` (`0x46a0d4`) | `Recuperar...` (`102`) while `isModified == 1`. |
| 10 | `0x4060a1` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) | Save-before-open failed/cancelled for new circuit. Aborts Open. |
| 11 | `0x4060fb` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en el almacenamiento del circuito."` (`0x46a124`) | Save-before-open failed for existing circuit. Aborts Open. |
| 12 | `0x406e92` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Apague el módulo antes de salir del programa."` (`0x46a190`) | `WM_CLOSE` / `Salir` (`905`) while `powerOn == 1`. Prevents exit. |
| 13 | `0x406ede` | `WndProc` | `0x23` (`MB_YESNOCANCEL \| MB_ICONQUESTION`) | `"Circuito modificado"` (`0x46a0bf`) | `"¿Guardar los cambios del circuito?"` (`0x46a0d4`) | `WM_CLOSE` / `Salir` (`905`) while `isModified == 1`. |
| 14 | `0x406f56` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en la grabación del nuevo circuito."` (`0x46a0f8`) | Save-before-exit failed/cancelled for new circuit. Prevents exit. |
| 15 | `0x406fb0` | `WndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Error en el almacenamiento del circuito."` (`0x46a124`) | Save-before-exit failed for existing circuit. Prevents exit. |
| 16 | `0x4082f6` | `ClientWndProc` | `0x10` (`MB_ICONERROR`) | `"Información"` (`0x46a07f`) | `"Primero debe retirar los cables y componentes."` (`0x46a1c8`) | Right-click board handle to delete/hide when at least one port on that board is occupied. Aborts deletion. |
| 17 | `0x408985` | `RecuperaCircuito` | `0x30` (`MB_OK \| MB_ICONWARNING`) | `"Error de archivos"` (`0x46a26f`) | `"Error con el nombre del archivo"` (`0x46a284`) | `GetOpenFileNameA` returned `0` (including user pressing Cancel!). Leaves workspace unchanged. |
| 18 | `0x408a03` | `RecuperaCircuito` | `0x30` (`MB_ICONWARNING`) | `"Error de archivos"` (`0x46a26f`) | `"Error en la lectura del archivo."` (`0x46a2a4`) | `std::ifstream` failed to open selected file (`!file`). Leaves workspace unchanged. |
| 19 | `0x408aa4` | `RecuperaCircuito` | `0x30` (`MB_ICONWARNING`) | `"Versión de programa"` (`0x46a2cb`) | `"El programa solo abre archivos de la versión 0.9.7"` (`0x46a2e0`) | Second token of file header `!= "0.9.7"`. Leaves workspace unchanged. |
| 20 | `0x409a06` | `GuardaCircuitoComo` | `0x30` (`MB_ICONWARNING`) | `"Error de archivos"` (`0x46a26f`) | `"El nuevo circuito no fue almacenado."` (`0x46a354`) | `GetSaveFileNameA` returned `0` (including user pressing Cancel!). Note: caller in `WndProc` ALSO displays #3/#5/#7/#10/#14 afterward (double-dialog quirk). |
| 21 | `0x409ae7` | `GuardaCircuito` | `0x30` (`MB_ICONWARNING`) | `"Error de archivos"` (`0x46a26f`) | `"El archivo no puede               ser almacenado."` (`0x46a37c`, preserves 15 literal spaces) | `std::ofstream` failed to open/create target path. |
| 22 | `0x40a04b` | `EjecutaFunciones` | `0x00` (`MB_OK`) | `"Información"` (`0x46a07f`) | `"El circuito posee realimentaciones y el límite de\niteraciones para hallar una solución fue alcanzado.\nLa simulación continuará con el último estado obtenido."` (`0x46a3c0`) | Simulation relaxation loop reached 1000 (`0x3e8`) iterations without converging. Simulation proceeds using last computed outputs. |

- **Malformed File Body Behavior:** After the header `"0.9.7"` check passes in `RecuperaCircuito` (`0x40888a`), the loader clears the workspace (`LimpiaMesa()`) and streams tokens directly without per-token stream error recovery or bounds validation on unknown board/chip IDs; corrupted/truncated files past line 1 produce partial/empty loads or undefined behavior (`UNKNOWN` exact crash boundaries without runtime fuzzing).

---

## 10. Manual-vs-Binary Reconciliation (`Simulador097.pdf` v1.0.1 vs Binary v0.9.7)

The supplied manual `Simulador097.pdf` (*Manual de Usuario, Versión 1.0.1*, 20 Sept 2010) documents the **commercial Version 1.0** release (see p. 16 About dialog), whereas `ConstructorVirtualDeCircuitos.exe` is the **free/academic Version 0.9.7** build (May 2011). Static verification against `disasm.txt`, `all_symbols.txt`, and `MENU 50` establishes the exact delta between the manual and the target binary:

| Topic | Manual v1.0.1 (`Simulador097.pdf`) | Shipped Binary v0.9.7 (`ConstructorVirtualDeCircuitos.exe`) | Clean-Room Guidance |
| --- | --- | --- | --- |
| **Elementos Didácticos** (§9, p. 7, Fig. 12) | Non-functional visual resistors, switches, pushbuttons, and 7-segment displays placed directly on protoboards via a `Didácticos` menu. | **Absent.** Zero symbols and no `Didácticos` menu in `MENU 50` (unused BMPs `2200..2307` and dead `4001..4052` factory table are likely leftover artifacts). | Omit for strict 0.9.7 parity (optional extension if targeting v1.0). |
| **Osciloscopio** (§12, p. 14, Fig. 19) | 9-port logic analyzer (8 data channels + bottom rising-edge trigger port; triggers on any channel change if trigger port is unconnected). | **Absent.** Zero `Osciloscopio` symbols or menu items (unused board type ID `7` between `6` and `8` was likely reserved for this/related modules). | Omit for strict 0.9.7 parity. |
| **Escenarios Virtuales** (§14, p. 15, Figs. 21–22) | Interactive Water Tank + Pump scenario (2 level sensors, motor, manual valve) and Traffic Intersection scenario (2 street sensors, traffic lights). | **Absent.** Zero scenario symbols or menu items (`WM_TIMER` vtable slot 0 loop over `boards[2..N-1]` at `0x406b39` is an empty hook). | Omit for strict 0.9.7 parity. |
| **Wire Color Picker Trigger** (§3, p. 4, Figs. 1 & 14) | Hovering cursor over a horizontal colored line below the DC power supply on the canvas. | **Toolbar Button `120` only.** `Cables::Color` (`0x403bc2`) has exactly one caller (`WndProc` @ `0x406187`); the horizontal swatch is drawn at `(scrollX+86..105, scrollY+2)` directly below button `120` as a passive indicator. | Trigger color picker from toolbar button `120` and render the swatch at top-left of viewport. |
| **Protoboard & IC Count Caps** (§1, p. 2) | Claims *"up to 10 protoboards, each with capacity for 8 ICs."* | **No hard-coded cap.** `WndProc` (`0x406221`) pushes unboundedly into `std::vector<Tablero*>`, and `Componentes::Nuevo` (`0x423190`) enforces no per-protoboard IC count limit beyond physical 64-column straddle space (8 × 16-pin DIPs fit side-by-side in 64 columns). | Do not enforce an artificial 10-protoboard / 8-IC limit. |
| **Confirmed Consistent Features** | Protoboard `A–E`/`F–J` & `1–64` grid, 3-of-5 editable wire segments, immutable wire colors, 5 V DC supply power lockout, active-HIGH LEDs/pushbuttons, active-LOW 7-seg (`a..g, p` × 4), `10/5/2/1 Hz` singleton timer, 88 TTL 74xx menu hierarchy, floating-HIGH inputs, bidirectional pins as outputs, `4×8×4` `TableroPLA`. | **100% matched** in binary disassembly and `MENU 50`. | Implement as specified in §§2–9. |

---

## 11. Unconfirmed / `UNKNOWN` Items Ledger

To maintain strict factual accuracy without guessing or copying binary assets:

1. **Individual Raster Sprite Pixel Dimensions & Artwork:** While the workspace canvas is confirmed `2000 × 1500` px (bitmap `1000`) and `TableroPLA` is confirmed `550 × 570` px (GDI `Rectangle`), the exact outer pixel `(width, height)` of the remaining board/component/indicator BMP sprites (`1002..1012`, `2001..2010`, `2200..2203`, `2250..2251`, `2300..2307`, `2400..2406`, `60`) are computed dynamically at runtime via `GetObjectA` (`0x4051cc..0x405500`, `0x4216d6`, `0x427b22`, `0x427ed2`) and were not extracted from `.rsrc` pixel headers (`UNKNOWN`). Exact port/handle/switch hitboxes in Section 5.2 and visual layouts in Manual Figs. 1–11 tightly constrain clean-room board layouts.
2. **Exact 7-Segment `FloodFill` Seed Coordinates (`TableroDeSieteSegmentos`):** The 33 port hitboxes and `a, b, c, d, e, f, g, p` × 4 port ordering are fully verified (`0x4258a4`, Manual Fig. 10), while the exact internal `(x, y)` `FloodFill` seed points inside each segment polygon on bitmap `1012` (`0x425ae2`) were not tabulated (`UNKNOWN`; clean-room implementations should draw vector/polygon 7-segment digits directly).
3. **Full Per-Gate Truth-Table Audit of All 88 `Chip74*::Funcion` Bodies:** All 88 constructors, menu IDs, DIP pin counts, 1-indexed pinout strings, custom `EstadoInicial` resets, the 4-chip `'V'`/`'G'` pin-tag quirk (`7483A`, `74164`, `74166`, `74191`), and `7447` vs `74247` differences were verified directly from disassembly. However, individual edge-case deviations from standard Texas Instruments 74LS datasheets inside the remaining uninspected `Funcion(bool*)` bodies (e.g., illegal `S=R=0` states on flip-flops, invalid BCD codes `10..15` on `7447`/`74247`, carry-lookahead vs ripple nuances on `74181`) are `UNKNOWN`.
4. **Unused Bitmap Resources (`2200..2203`, `2250..2251`, `2300..2307`):** Present in `.rsrc` (`inspect_pe_resources`) but never referenced by any `LoadBitmapA` call in `.text`; likely leftover artwork from `Elementos Didácticos` / v1.0 modules, exact per-ID mapping `UNKNOWN`.
5. **Runtime GDI / Wine / OS-Specific Visual Nuances:** No live execution capture on Windows was performed (static PE + unstripped disassembly + manual analysis only); sub-pixel Win32 font metrics (`MS Sans Serif 8pt`, `TextOutA` default system font for `"74LS..."` silkscreen and PLA `"A B C D"`/`"W X Y Z"` labels) and GDI `FloodFill` boundary color sensitivity are `UNKNOWN`.
