# HERMES DESK — Skills por agente (v2.0.0)

Paquete derivado de `HERMES_DESK_Protocolo_Maestro_v2.md` (fuente única de verdad).

```
hermes-desk-skills/
├── README.md
├── _shared/                  # contexto común (cargar según necesidad)
│   ├── core-rules.md         # R-01…R-16 + etiquetas de procedencia  → TODOS los agentes
│   ├── desk-architecture.md  # roles y ciclo S0–S9
│   ├── data-contracts.md     # snapshot, frescura, buffers MT5, pruebas
│   ├── schemas.md            # LayerReport, TradePlan, RiskVerdict, ExecutionReport, diario
│   ├── risk-and-limits.md    # §7 completo
│   ├── tool-contracts.md     # interfaz de herramientas
│   ├── desk_config.yaml      # parámetros (arranca en L0 / conservador)
│   └── buffers_map.yaml      # plantilla: completar con los buffers reales
└── a00…a13/SKILL.md          # un skill por agente (frontmatter name/description + prompt + especificación)
```

## Integración con Hermes Agent
1. Copia cada carpeta `aNN-*` como skill/perfil y asígnale **solo** el toolset de su SKILL.md (principio de contención: Execution es el único con escritura).
2. Monta `_shared/` como contexto de lectura accesible por ruta relativa, o inclúyelo en el prompt del agente si tu configuración no resuelve rutas.
3. Verifica la sintaxis exacta de skills/toolsets de tu versión de Hermes; el formato aquí es SKILL.md con frontmatter `name`/`description`, ajustable.
4. Mantén `autonomy_level: L0` (shadow) hasta cumplir los criterios de §8.1 y §18.4.

## Mantenimiento
Si cambias reglas, edita primero el documento maestro y regenera estos archivos para evitar divergencias.
