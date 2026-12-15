# Auditoría técnica — Atelier Digital

**Fecha:** 15-12-2026 · **Rama:** `arena/c2af931b-atelier-digital`  
**Alcance:** lectura de la aplicación Angular/SSR, servicios, componentes, datos, API Express, configuración y pruebas presentes. Auditoría estática; no se considera certificación de seguridad ni revisión legal.

## Resumen ejecutivo

Atelier Digital ya es un **prototipo funcional de suite operativa frontend**, con diez áreas de trabajo, catálogos extensos, edición/preview visual, gestión personal y una capa de servicios backend. No es todavía una plataforma de publicación/distribución masiva plenamente operativa: faltan persistencia multiusuario, autenticación/autorización, integraciones reales con canales y pagos, procesos de publicación, garantías de entrega/observabilidad y pruebas de regresión. La interfaz promete capacidades más amplias que las integraciones actualmente conectadas.

La arquitectura actual es esencialmente **Angular standalone + Signals + SSR**, con Express como API en `src/server.ts`, datos de referencia estáticos en `src/app/data`, almacenamiento local del navegador para estado personal y un archivo local para los eventos de analítica. El Agente Creativo y la extracción de marca dependen de `GEMINI_API_KEY`. Las vistas se seleccionan por estado, no mediante rutas Angular (el router está vacío).

## Funcionalidad encontrada

- **Estudio:** selección de producto y estilo, canvas/preview, ajustes y exportación; agente creativo y extracción de identidad de marca vía API Gemini.
- **Catálogo / Estilos / Matriz:** consulta de catálogo de infoproductos, biblioteca grande de estilos y compatibilidad/paquetes; favoritos y filtrado.
- **Biblioteca:** proyectos y backup/importación JSON; contenido principal en `localStorage`.
- **Growth:** enlaces UTM, configuración de campaña y snippets/tracker, recolección/reportes de eventos, simulación de recorrido y QR.
- **CRM / Kanban / Hábitos / Calendario:** CRUD local para contactos, tareas y eventos; seguimiento de hábitos y calendario.
- **Recursos de diseño:** rutas Express para catálogo, bundle y snippet de temas/patrones desde `public/assets/aistudio` (directorio no aparece en el inventario actual de `public`).
- **Exportación:** generación de código/activos desde el estado del estudio.

## Hallazgos prioritarios

### P0 — antes de exponer públicamente
1. **API de analítica sin autenticación ni autorización** (`src/server.ts`, `/api/growth/*`). Cualquiera puede enviar eventos, leer reportes y borrar todos los eventos de un `siteId`; además CORS es `*`. Limitar CORS por origen no reemplaza autorización. Separar ingestión pública de endpoints privados, autenticar dashboard, autorizar por cuenta/sitio, añadir protección contra abuso y rate limit.
2. **Persistencia de analítica frágil para producción**: carga/reescritura de un JSON local por evento (`loadGrowthEvents` / `persistGrowthEvents`). No es segura ante escrituras concurrentes, escala horizontal, despliegues efímeros ni grandes volúmenes. Migrar a DB/cola y definir retención, copias de seguridad y borrado.
3. **Datos personales en `localStorage`** (CRM, proyectos, hábitos y configuración): no están cifrados ni respaldados/sincronizados; se pierden al cambiar dispositivo/perfil. No almacenar datos de clientes reales sensibles antes de definir autenticación, control de acceso, privacidad y ciclo de vida.
4. **Seguridad de snippets de campaña**: Growth genera scripts HTML/JS ejecutables en sitios externos; requiere revisar sanitización de texto/URLs y encoding de cada valor inyectado, CSP, permisos, dominios de destino y seguridad de enlaces. `sanitizeExternalUrl` no constituye validación completa de URL/allowlist.

### P1 — fiabilidad y operación
5. **Funciones aparentes pero no conectadas a canales externos**: no se encontraron conectores de checkout, pagos, email/CRM SaaS, redes sociales, marketplaces ni publicación/entrega digital. Los ejemplos contienen `tusitio.com`; simulación no equivale a datos de negocio. Crear adaptadores con credenciales servidor-side, sandbox, webhooks firmados y estados idempotentes.
6. **Exportaciones y contenido**: probar productos finales descargados en navegadores y formatos reales; verificar que HTML/CSS exportado esté completo, accesible, utilizable comercialmente y no dependa de estado de sesión. Mantener trazabilidad de licencias/derechos de assets y fuentes.
7. **Navegación sin URL**: `src/app/app.routes.ts` está vacío; seleccionar una vista sólo cambia signal. No hay deep links, historial/ruta directa ni manejo claro de recarga/compartir estado.
8. **Importación de backup JSON**: revisar validación de esquema, tamaños, valores desconocidos y compatibilidad de versiones. Validar que no se importen objetos inválidos que rompan la UI.
9. **Manejo de errores API**: cobertura desigual de `fetch`, respuesta fallida y estados vacíos; algunas acciones optimistas podrían informar éxito sin persistencia. Añadir contratos tipados y errores visibles/reintentos apropiados.
10. **SSR vs navegador**: hay servicios con guardas `isPlatformBrowser`; revisar sistemáticamente cada acceso a `window`, `localStorage`, fechas aleatorias y diferencias de render para evitar fallos/hidratación.

### P2 — mantenibilidad y calidad
11. Componentes grandes (Growth ~1.4k líneas, Studio ~1.6k, Live Preview ~1k) y datasets enormes en TypeScript elevan el coste de revisión y bundle. Separar componentes/funciones de dominio y cargar recursos pesados bajo demanda.
12. Las pruebas actuales son prácticamente un smoke test (`app.spec.ts` crea la app). No se ven pruebas de servicios, APIs, import/export, accesibilidad, flujos críticos ni integración SSR.
13. Verificar accesibilidad WCAG de interacciones reales (teclado, foco, contraste, etiquetas, modales, mensajes de estado) y responsive con pruebas automatizadas.
14. Revisar catálogo/datasets por duplicados, IDs, consistencia y procedencia/licencia; no asumir que la etiqueta “WCAG AA Auditado” por sí sola certifica todos los temas/estados.
15. Configurar CI con install reproducible, build de producción, lint, pruebas, análisis de dependencias/SBOM y escaneo de secretos. En este entorno `npm install --ignore-scripts --no-audit --no-fund` falló en npm con `Cannot read properties of null (reading 'edgesOut')`; por ello no fue posible ejecutar build/tests/lint. No inferir que el código compila hasta repetir instalación en una configuración limpia y corregir/aislar el fallo de npm.

## Mapa de arquitectura para próximas fases

- `src/app/app.ts`, `app.html`: shell, navegación y composición de vistas.
- `src/app/components/`: diez áreas funcionales y componentes compartidos (preview, export, documentación, emblema vectorial).
- `src/app/models/`: contratos de estudio y freelancer.
- `src/app/data/`: catálogos estáticos de productos, estilos, compatibilidad, bundles y vectores.
- `src/app/services/studio-state.ts`: estado principal, selección, agente Gemini, brand kit, proyectos, favoritos y backup.
- `src/app/services/freelancer-service.ts`: persistencia local de CRM, kanban, hábitos y calendario.
- `src/app/services/growth-service.ts`: colector/reportes, UTM, campañas, snippets y QR.
- `src/app/services/design-system-resources.ts`: consumo/cache de endpoints de recursos.
- `src/app/services/code-exporter.ts`: exportación de código.
- `src/server.ts`: SSR Express, endpoints de recursos, Gemini y analítica.

## Secuencia recomendada

1. Reproducir instalación/build en limpio y establecer CI; documentar variables de entorno y despliegue SSR.
2. Definir modelo de usuario/espacio/proyecto y límites de privacidad; implementar auth y persistencia DB con migraciones.
3. Cerrar superficies API: autorización, validación de esquemas, rate limits, CORS explícito, logs seguros, límites de tamaño y tests de abuso.
4. Endurecer el ciclo de creación/exportación: almacenamiento de activos, versiones, licencias, generación reproducible y QA automatizado.
5. Integrar primero un canal y un proveedor de cobro/entrega mediante adaptadores/webhooks, antes de perseguir una lista amplia de plataformas.
6. Añadir rutas profundas, pruebas por flujos y telemetría operativa; después escalar canales orgánicos con métricas confiables.

## Verificación realizada y límites

- Inspección del árbol completo de `src` (aprox. 34,500 líneas, incluidos datasets), configuración Angular/TypeScript, `package.json`, `.env.example`, tests, servicios y rutas Express.
- Búsqueda de endpoints, llamadas fetch, variables y marcadores TODO/mock relevantes.
- Durante la auditoría inicial la instalación con npm 10 falló en el propio gestor; se resolvió instalando con npm 12.2.3. Tras la actualización de dependencias, `npm run build`, `npm test -- --watch=false` y `npm run lint` finalizaron correctamente (el único test sigue siendo el smoke test de creación de la app).
- Esta revisión es un mapa inicial para continuar el desarrollo; antes de producción debe complementarse con pruebas más amplias, análisis dinámico y revisión de seguridad de despliegue.
