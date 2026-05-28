# TrustFetch

**TrustFetch** es una herramienta de información del sistema para la terminal, escrita en **Rust**. Inspirada en [fastfetch](https://github.com/fastfetch-cli/fastfetch) y neofetch, pero con identidad propia: diseño en dos columnas, temas cuidados, barras de progreso y configuración en TOML.

> *Reliable system insight* — rápida, elegante y personalizable.

---

## Vista previa

```
  ╭──────────────────────────╮     TrustFetch  Reliable system insight
  │  ▄▀▀▀▄  TrustFetch       │     ────────────────────────────────────
  │ ▐ ▓▓▓ ▌  ─────────────   │     ◆ usuario @ hostname
  │  ▀▄▄▄▀   Reliable info   │
  ╰──────────────────────────╯     ▸ System
       ◆ verified output ◆           OS          Arch Linux rolling
                                     Kernel      6.x.x-arch1-1
                                     Memory      3.7 / 15.5 GiB ████░░░░░░░░░░░░░░ 24%
                                     ...
```

---

## Características

| Característica | Descripción |
|----------------|-------------|
| **Layout profesional** | Logo ASCII a la izquierda, datos estructurados a la derecha |
| **5 temas** | `trust`, `ocean`, `ember`, `frost`, `mono` |
| **Barras de progreso** | Memoria, swap y discos con porcentaje visual |
| **Secciones modulares** | System, Hardware, Environment, Network, colores |
| **Logos oficiales (Fastfetch)** | Descarga el ASCII oficial desde el repo de fastfetch y lo cachea localmente |
| **Config TOML** | Activa/desactiva secciones, cambia tema, tagline y campos custom |
| **Salida JSON** | Integración con scripts y automatización |
| **Binario único** | Compilado en Rust, optimizado para release (LTO, strip) |

---

## Requisitos

- **Rust** 1.70+ (edition 2021)
- **Linux** (probado en Arch; usa `/etc/os-release`, `/proc`, `/sys`)
- Terminal con soporte de **colores truecolor** (recomendado)
- Fuente **Nerd Font** opcional para iconos (`use_icons = true`)
- (Opcional) **curl** para bajar logos más rápido/compatible (si no existe, usa HTTP interno)

---

## Logos (Fastfetch)

TrustFetch puede mostrar **logos ASCII oficiales** descargándolos desde el repositorio de Fastfetch:

- **Fuente**: `https://github.com/fastfetch-cli/fastfetch/tree/dev/src/logo/ascii`
- **Descarga**: usa `raw.githubusercontent.com` para obtener `.../<distro>.txt`
- **Caché**: `~/.cache/trustfetch/logos/` (TTL aprox. 24h)
- **Fallback**: si no hay red o el logo no existe, usa el logo interno de TrustFetch

Nota: algunos logos de fastfetch incluyen marcadores de color (`$1`, `$2`, `${...}`); TrustFetch los limpia antes de renderizar para que el ASCII se vea bien con el tema.

---

## Instalación

### Desde el código fuente

```bash
git clone https://github.com/staFF6773/TrustFetch.git
cd TrustFetch
cargo build --release
```

El binario queda en `target/release/trustfetch`.

```bash
# Instalación global (opcional)
sudo cp target/release/trustfetch /usr/local/bin/
```

### Generar configuración

```bash
trustfetch --gen-config
```

Crea `~/.config/trustfetch/config.toml` a partir de `config.example.toml`.

---

## Uso

```bash
trustfetch                  # Vista por defecto (tema trust)
trustfetch --theme ocean    # Cambiar tema
trustfetch --compact        # Layout más compacto
trustfetch --no-logo        # Solo información, sin logo
trustfetch --json           # Salida JSON
trustfetch -c ~/mi.toml     # Config personalizada
trustfetch --help           # Ayuda completa
```

### Opciones CLI

| Opción | Descripción |
|--------|-------------|
| `-c`, `--config <ruta>` | Archivo de configuración |
| `-t`, `--theme <nombre>` | Tema: `trust`, `ocean`, `ember`, `frost`, `mono` |
| `--compact` | Menos líneas y separadores |
| `--no-logo` | Oculta la columna del logo |
| `--json` | Exporta toda la info detectada en JSON |
| `--gen-config` | Genera config en `~/.config/trustfetch/` |

---

## Configuración

Archivo por defecto: `~/.config/trustfetch/config.toml`

```toml
[display]
show_logo = true
compact = false
bar_width = 18
use_icons = true
title = "TrustFetch"

[logo]
source = "distro"           # distro | ascii_file | image
# path = "/ruta/logo.txt"   # ascii_file
# path = "/ruta/logo.png"   # image (usa `chafa` si está instalado)
# width = 32                # image (celdas)
# height = 16               # image (celdas)
padding_right = 3

[theme]
preset = "trust"   # trust | ocean | ember | frost | mono
# [theme.colors]            # overrides opcionales (hex o [r,g,b])
# accent = "#D4AF37"

# [themes.cyber]            # theme nombrado: usa `preset = "cyber"`
# accent = "#00E5FF"
# label = "#B2FF59"

[sections]
system = true
hardware = true
software = true
network = true
colors = true

[custom]
tagline = "Reliable system insight"

[[custom.fields]]
label = "Editor"
command = "which nvim 2>/dev/null || which vim"
```

### Campos personalizados

Cada entrada en `[[custom.fields]]` ejecuta un comando shell y muestra el resultado:

```toml
[[custom.fields]]
label = "Git"
command = "git --version | head -1"
```

---

## Temas

| Preset | Estilo |
|--------|--------|
| **trust** | Dorado + azul suave (por defecto) |
| **ocean** | Cian / teal |
| **ember** | Naranja cálido |
| **frost** | Gris azulado frío |
| **mono** | Escala de grises |

```bash
trustfetch --theme ember
```

---

## Información detectada

### System
- Distro y versión (`/etc/os-release`)
- Kernel y arquitectura
- Uptime y hora de arranque
- Modelo del host (DMI)

### Hardware
- CPU (nombre y núcleos físicos/lógicos)
- GPU (vía `/sys/class/drm`)
- RAM y swap con barras
- Discos montados (hasta 3, prioriza `/`)

### Environment
- Escritorio / sesión (XDG, Wayland)
- Shell y terminal
- Paquetes (`pacman`, `dpkg`, `rpm`, `nix-store`…)
- Locale

### Network
- IP local (UDP trick)

---

## Estructura del proyecto

```
TrustFetch/
├── Cargo.toml
├── config.example.toml
├── README.MD
└── src/
    ├── main.rs       # Entrada y CLI
    ├── cli.rs        # Argumentos (clap)
    ├── config.rs     # Carga TOML
    ├── display.rs    # Renderizado y layout
    ├── theme.rs      # Paletas de color
    ├── logo.rs       # Logos ASCII por distro
    └── info/
        ├── mod.rs
        ├── system.rs
        ├── hardware.rs
        └── software.rs
```

---

## JSON

Útil para scripts, widgets o integración con otros tools:

```bash
trustfetch --json | jq '.hostname, .memory'
```

---

## Comparación rápida

| | TrustFetch | fastfetch | neofetch |
|---|:---:|:---:|:---:|
| Lenguaje | Rust | C | Bash |
| Config | TOML | JSONC | Bash |
| Identidad visual | Propia (Trust) | Genérica | Clásica |
| JSON | ✅ | ✅ | ❌ |
| Mantenimiento neofetch | — | ✅ | ❌ Archivado |

---

## Desarrollo

```bash
cargo build          # Debug
cargo build --release
cargo run -- --theme frost
```

---

## Licencia

[GNU GPLv3](LICENSE).

---

## Créditos

Inspirado por la comunidad de **fastfetch**, **neofetch** y fetch tools en Rust. Hecho para quien quiere algo distinto: más limpio, más personal y con la marca **TrustFetch**.
