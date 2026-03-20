# rust-full-server

Servidor backend asíncrono construido con **Rust**, que combina un servidor HTTP/WebSocket con persistencia en **SQLite** y una arquitectura basada en eventos mediante un **bus de mensajes** interno.

---

## Tabla de contenidos

- [Características](#características)
- [Tecnologías](#tecnologías)
- [Arquitectura](#arquitectura)
- [Estructura del proyecto](#estructura-del-proyecto)
- [Base de datos](#base-de-datos)
- [Protocolo WebSocket](#protocolo-websocket)
- [Flujo de datos](#flujo-de-datos)
- [Rutas HTTP](#rutas-http)
- [Cliente de prueba](#cliente-de-prueba)
- [Instalación y ejecución](#instalación-y-ejecución)

---

## Características

- ⚡ **Servidor asíncrono** con `tokio` y `axum`
- 🔌 **WebSocket** en tiempo real
- 🗃️ **SQLite** embebido con modo WAL para alta concurrencia
- 📡 **Bus de eventos** interno con canales `broadcast` de tokio
- 🆔 **UUIDs v7** ordenados cronológicamente
- 📄 **Cliente web de prueba** servido como fichero estático
- 🔒 **Memory-safe** gracias a las garantías de Rust en tiempo de compilación

---

## Tecnologías

| Crate | Versión | Uso |
|---|---|---|
| [`tokio`](https://tokio.rs) | 1.49 | Runtime asíncrono |
| [`axum`](https://github.com/tokio-rs/axum) | 0.8 | Framework HTTP + WebSocket |
| [`serde`](https://serde.rs) / `serde_json` | 1.0 | Serialización/deserialización JSON |
| [`rusqlite`](https://github.com/rusqlite/rusqlite) | 0.37 | Cliente SQLite (bundled) |
| [`uuid`](https://github.com/uuid-rs/uuid) | 1.19 | Generación de UUIDs v7 |
| [`chrono`](https://github.com/chronotope/chrono) | 0.4 | Fechas y horas |
| [`futures`](https://github.com/rust-lang/futures-rs) | 0.3 | Utilidades async (split de streams) |

---

## Arquitectura

El servidor se estructura en tres capas desacopladas que se comunican exclusivamente a través del **EventBus**:

```
┌─────────────────────────────────────────────────────┐
│                    Cliente WS / HTTP                │
└───────────────────────┬─────────────────────────────┘
                        │ WebSocket / HTTP
┌───────────────────────▼─────────────────────────────┐
│                  Capa de servidor                   │
│         (axum · router · ws_handler)                │
└───────────────────────┬─────────────────────────────┘
                        │ EventBus (broadcast channel)
         ┌──────────────┴──────────────┐
         │                             │
┌────────▼────────┐          ┌─────────▼────────┐
│   WebSocket     │          │    Database       │
│   (↑ envía      │          │  (SQLite + WAL)   │
│    mensajes al  │          │  (persiste        │
│    cliente)     │          │   mensajes)       │
└─────────────────┘          └──────────────────┘
```

### Componentes principales

| Componente | Archivo | Responsabilidad |
|---|---|---|
| `main` | `src/main.rs` | Inicialización y arranque |
| `Database` | `src/database.rs` | Persistencia en SQLite |
| `EventBus` | `src/event.rs` | Canal de eventos broadcast |
| `server` | `src/server/server.rs` | Bind del puerto TCP |
| `router` | `src/server/router.rs` | Definición de rutas |
| `ws_handler` | `src/server/ws.rs` | Lógica WebSocket |
| `ServerState` | `src/server/types.rs` | Estado compartido entre handlers |
| `static_index` | `src/server/static_file.rs` | Sirve `public/index.html` |

---

## Estructura del proyecto

```
full-server/
├── public/
│   └── index.html          # Cliente web de prueba (WS tester)
├── src/
│   ├── misc/
│   │   └── migration.sql   # Migración inicial de la base de datos
│   ├── server/
│   │   ├── mod.rs
│   │   ├── router.rs       # Definición de rutas
│   │   ├── server.rs       # Arranque del servidor TCP
│   │   ├── static_file.rs  # Sirve ficheros estáticos
│   │   ├── types.rs        # Tipos: ServerState, ClientEvent, ServerEvent
│   │   └── ws.rs           # Handler y lógica WebSocket
│   ├── database.rs         # Capa de persistencia SQLite
│   ├── event.rs            # Bus de eventos (broadcast)
│   └── main.rs             # Punto de entrada
├── tmp/
│   └── data.sqlite3        # Base de datos (generada en runtime)
├── Cargo.toml
└── README.md
```

---

## Base de datos

La base de datos se crea automáticamente en `tmp/data.sqlite3` al arrancar el servidor. La migración se ejecuta desde `src/misc/migration.sql`:

```sql
CREATE TABLE IF NOT EXISTS message (
  id         TEXT PRIMARY KEY,
  content    TEXT NOT NULL,
  created_at TEXT DEFAULT (datetime('now'))
);
```

### Configuración SQLite

El servidor aplica los siguientes PRAGMAs para optimizar rendimiento y concurrencia:

| PRAGMA | Valor | Motivo |
|---|---|---|
| `journal_mode` | `WAL` | Lecturas y escrituras concurrentes |
| `foreign_keys` | `ON` | Integridad referencial |
| `synchronous` | `NORMAL` | Balance rendimiento/durabilidad |
| `cache_size` | `-10000` (≈10 MB) | Caché en memoria |
| `busy_timeout` | `5000` ms | Reintento en bloqueos |
| `temp_store` | `MEMORY` | Tablas temporales en RAM |

---

## Protocolo WebSocket

El endpoint WebSocket se encuentra en `ws://localhost:8080/ws`.

Los mensajes se intercambian en **JSON** usando un campo `"type"` como discriminante.

### Cliente → Servidor

| Tipo | Campos | Descripción |
|---|---|---|
| `message` | `content: String` | Envía un mensaje para persistir |

```json
{
  "type": "message",
  "content": "Hola mundo"
}
```

### Servidor → Cliente

| Tipo | Campos | Descripción |
|---|---|---|
| `text` | `content: String` | Confirmación tras guardar el mensaje |
| `error` | `content: String` | Error de parseo u otro fallo |

```json
{ "type": "text",  "content": "Saved: Hola mundo" }
{ "type": "error", "content": "parse error: ..." }
```

---

## Flujo de datos

```
Cliente WS
    │
    │  { "type": "message", "content": "Hola" }
    ▼
ws_handler
    │
    │  EventBus::send(SaveMessage("Hola"))
    ▼
EventBus (broadcast)
    │
    ├──► Database listener
    │         │  INSERT INTO message (id, content) VALUES (uuid_v7, "Hola")
    │         │  EventBus::send(SendMessage("Saved: Hola"))
    │         ▼
    └──► ws_handler listener
              │  { "type": "text", "content": "Saved: Hola" }
              ▼
          Cliente WS
```

1. El cliente envía un mensaje por WebSocket.
2. El handler lo deserializa y publica `SaveMessage` en el `EventBus`.
3. El listener de `Database` recibe el evento, inserta el registro en SQLite con un UUID v7 y publica `SendMessage`.
4. El listener del WebSocket recibe `SendMessage` y reenvía la confirmación al cliente.

---

## Rutas HTTP

| Método | Ruta | Descripción |
|---|---|---|
| `GET` | `/` | Sirve `public/index.html` (cliente de prueba) |
| `GET` | `/ws` | Upgrade a conexión WebSocket |

---

## Cliente de prueba

Al acceder a `http://localhost:8080/` se sirve un cliente web interactivo (`public/index.html`) que permite:

- **Conectar/desconectar** del WebSocket con un botón.
- **Enviar mensajes** de texto al servidor.
- **Acciones rápidas** predefinidas (`hello`, `ping`, `encrypt this`, etc.).
- **Log de eventos** en tiempo real con codificación por color:
  - 🔵 `↑ SENT` — mensaje enviado
  - 🟢 `↓ RECV` — mensaje recibido
  - 🟠 `● SYS` — evento del sistema
  - 🔴 `✕ ERR` — error

---

## Instalación y ejecución

### Requisitos

- [Rust](https://www.rust-lang.org/tools/install) (edition **2024**, estable ≥ 1.85)
- No se requiere SQLite instalado en el sistema (viene **bundled** con `rusqlite`)

### Clonar y ejecutar

```bash
git clone <repositorio>
cd full-server

# Modo desarrollo
cargo run

# Modo release (recomendado para producción)
cargo build --release
./target/release/rust-full-server
```

El servidor arranca en **`http://0.0.0.0:8080`**.

### Verificar

```bash
# Abrir el cliente de prueba en el navegador
open http://localhost:8080

# O probar el WebSocket desde la terminal
curl -i -N \
  -H "Connection: Upgrade" \
  -H "Upgrade: websocket" \
  -H "Sec-WebSocket-Version: 13" \
  -H "Sec-WebSocket-Key: $(openssl rand -base64 16)" \
  http://localhost:8080/ws
```
