import { VisualStyle } from '../models/studio.models';
export const VISUAL_STYLES: VisualStyle[] = [
  {
    "id": "001",
    "code": "EST-001",
    "name": "BENTO GRID",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Organización modular estilo bento box japonés. Múltiples tarjetas de bordes redondeados (ROUND_TWELVE). Disposición asimétrica pero matemáticamente balanceada con jerarquía visual clara. Cards de tamaño variable (1×1, 2×1, 2×2, 1×3). Cada card es una unidad de información autónoma con su propio micro-diseño interior. Ideal para dashboards, reportes densos y portfolios de servicios. Espaciado interior uniforme entre tarjetas (GAP: 12-16px). Sombras suaves para elevar las cards del fondo.",
    "niches": [
      "Tech startups y SaaS (presentaciones de producto)",
      "Personal branding de diseñadores y creativos",
      "Informes ejecutivos y dashboards de KPIs",
      "Portfolios y showcases de servicios"
    ],
    "idealProducts": [
      "Pitch decks",
      "Media kits",
      "Annual reports",
      "Brand showcases"
    ],
    "buyerProfile": "Tech startups y SaaS (presentaciones de producto)",
    "msdSpecs": {
      "paletteNote": "Brand Kits, Pitch Decks, Social Media, Course Slides",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie organic · Radio 14px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0F0F0F",
      "surface": "#0F0F0F",
      "card": "#1A1A2E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#6366F1",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "002",
    "code": "EST-002",
    "name": "SWISS STYLE (INTERNATIONAL TYPOGRAPHIC STYLE)",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🟡 Moderada",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "Máxima claridad objetiva nacida en Suiza en los años 50. Cuadrículas estrictas de 12 columnas con baseline grid de 8px. Tipografía como elemento visual principal — el tipo ES el diseño. Jerarquía matemática perfecta: H1 en 72-96pt, H2 en 36-48pt, body en 10-12pt. Sin decoraciones superfluas. La información comunica por sí sola. Fotografía en blanco y negro o a sangre, nunca con marcos. Líneas de 1-2px como únicos elementos decorativos. Asimetría controlada dentro de una cuadrícula perfectamente definida. El espacio negativo es el elemento de lujo principal.",
    "niches": [
      "Consultoría y servicios profesionales de élite",
      "Arquitectura, diseño industrial, ingeniería",
      "Publicaciones académicas y whitepapers de alto nivel",
      "Marcas de lujo austero (Muji, Braun, Vitsœ)"
    ],
    "idealProducts": [
      "Whitepapers",
      "Metodologías propietarias",
      "Propuestas ejecutivas"
    ],
    "buyerProfile": "Consultoría y servicios profesionales de élite",
    "msdSpecs": {
      "paletteNote": "#FFFFFF / #DC2626 / #09090B",
      "typographyNote": "Outfit (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Superficie geometric · Radio 0px · Borde 2px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F4F4F5",
      "card": "#FAFAFA",
      "text": "#09090B",
      "mutedText": "#52525B",
      "accent": "#DC2626",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "003",
    "code": "EST-003",
    "name": "SPLIT-SCREEN IMPACT",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🟡 Moderada",
    "difficulty": "🟢 Baja",
    "ticketRange": "€197-€697",
    "minPriceEur": 197,
    "prompt": "Impacto inmediato por contraste absoluto. División de pantalla en proporciones variables (50/50, 60/40, 70/30). Un lado: bloque de color sólido ultra-vibrante con tipografía invertida en blanco. El otro lado: fondo neutro (blanco o negro) con contenido informativo estructurado. La línea divisoria puede ser vertical, diagonal (15-20°) o curva suave. Opciones: foto a sangre en un lado + color sólido en el otro. La tensión visual entre ambos lados es el motor del diseño. Tipografía cruzando la línea divisoria para crear unidad entre los dos mundos.",
    "niches": [
      "Portadas de ebooks y lead magnets",
      "Presentaciones de lanzamiento de producto",
      "Material de ventas para coaches y consultores",
      "Slides de apertura de webinars y conferencias"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Portadas de ebooks y lead magnets",
    "msdSpecs": {
      "paletteNote": "Launch Decks, One-Sheets, Event Promo, Flashcards",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie flat · Radio 8px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "004",
    "code": "EST-004",
    "name": "BRUTALIST",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟢 Baja",
    "ticketRange": "€197-€597",
    "minPriceEur": 197,
    "prompt": "Honestidad estructural llevada al extremo estético. Tipografías de sistema en escala épica (120-200pt para H1). Sin redondeos — todo esquinas en 90° perfectos. Cajas de contenido con bordes negros de 3-5px. Fondos en colores planos sin gradiente: amarillo advertencia, rojo señal, o blanco crudo. Sin sombras — los bordes gruesos definen la profundidad. Tablas con líneas visibles pesadas. Números y datos en escala masiva como elementos gráficos. La imperfección calculada es la sofisticación. Columnas desalineadas intencionalmente. Texto subrayado como único énfasis.",
    "niches": [
      "Startups disruptivas y marcas anti-establishment",
      "Industrias creativas, música, arte contemporáneo",
      "Contenido editorial provocador y revistas alternativas",
      "Agencias de publicidad creativa y estudios de diseño"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Startups disruptivas y marcas anti-establishment",
    "msdSpecs": {
      "paletteNote": "#020B14 / #06B6D4 / #ECFEFF",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie brutal · Radio 4px · Borde 3px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #06B6D4",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "005",
    "code": "EST-005",
    "name": "GLASSMORPHISM",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🟡 Moderada",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "Profundidad atmosférica mediante transparencia estratificada. Fondo: gradiente de colores vivos (azul+púrpura, rosa+naranja, teal+verde) con formas borrosas de gran escala superpuestas. Paneles de contenido: background rgba(255,255,255,0.12) + backdrop- filter blur(20-40px) + border 1px solid rgba(255,255,255,0.20). Efecto cristal esmerilado premium. Texto blanco o muy claro sobre paneles. Múltiples capas de profundidad: fondo base → formas flotantes → cards de cristal → contenido. Sombra bajo las cards: 0 8px 32px rgba(31,38,135,0.37). Brillo sutil en borde superior de cada card para simular reflexión de luz real.",
    "niches": [
      "Apps de finanzas, crypto y tecnología premium",
      "Materiales de marketing para productos de lujo digital",
      "Presentaciones de startups tech y SaaS",
      "Brand kits para marcas lifestyle y wellness premium"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Apps de finanzas, crypto y tecnología premium",
    "msdSpecs": {
      "paletteNote": "Social Templates, Creator Kits, Course Slides",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie glass · Radio 16px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#38BDF8",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "006",
    "code": "EST-006",
    "name": "CLAYMORPHISM",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟠 Alta",
    "ticketRange": "€397-€1,097",
    "minPriceEur": 397,
    "prompt": "Volumetría táctil digital. Formas 3D suaves e infladas como plastilina premium. Sistema de sombras triple: (1) sombra exterior grande y suave para separar del fondo, (2) inner shadow en borde superior e izquierdo para simular luz, (3) inner shadow más oscura en borde inferior para profundidad. Colores: pasteles saturados vibrantes — no colores pálidos, sino versiones candy de cada tono. Superficies aparentemente táctiles y blandas. Iconos y elementos UI inflados como globos de goma. Fondos en gradientes pastel muy suaves. La UI parece sacada de un mundo de juguetes de lujo. Tipografía redondeada complementa la estética inflada.",
    "niches": [
      "Apps educativas para niños y materiales escolares",
      "Marcas de bienestar y wellness con tono amigable",
      "Productos digitales para creadores de contenido",
      "Interfaces de apps de productividad para jóvenes adultos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Apps educativas para niños y materiales escolares",
    "msdSpecs": {
      "paletteNote": "Nunito / Quicksand",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Soft shadows, pastel palette, 3D depth illusion",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "007",
    "code": "EST-007",
    "name": "SKEUOMORPHIC LUXURY",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Hiperrealismo material en formato digital. Cada superficie simula un material físico real de alta gama. Opciones de material: (A) Cuero grabado con grain texture sutil y costura visible, (B) Papel de algodón premium con fibras visibles y sombra propia, (C) Madera de nogal oscuro con veta fotorrealista, (D) Metal cepillado con reflexiones lineales de luz. Componentes UI: Botones con relieve real (emboss), etiquetas metálicas estampadas, anillas de carpeta realistas. Iluminación consistente desde arriba-izquierda en todos los elementos. Tipografía serif clásica grabada en la superficie, no flotando.",
    "niches": [
      "Marcas de lujo tradicional (relojes, joyería, moda)",
      "Editoriales premium y libros de alta gama",
      "Consultoras de patrimonio y gestión de inversiones",
      "Portfolios para artesanos y makers de alto nivel"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de lujo tradicional (relojes, joyería, moda)",
    "msdSpecs": {
      "paletteNote": "Luxury Heritage, Premium Reports, Legal, High-End Brand",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Old Style Serif, Cream paper BG (#FAF8F5),",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#3E2723",
      "mutedText": "#52525B",
      "accent": "#6D4C41",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "008",
    "code": "EST-008",
    "name": "GRAINY / NOISE ORGANIC",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟡 Media",
    "ticketRange": "€197-€797",
    "minPriceEur": 197,
    "prompt": "Anti-perfección digital como declaración estética. Superposición de ruido SVG o CSS (opacity 0.04-0.08) sobre todos los fondos para eliminar el aspecto plástico digital. Fondos en gradientes suaves de colores tierra cálidos (ocre → siena → terracota → crema). Ilustraciones vectoriales con líneas de trazo irregular simulando dibujo a mano. Tipografía con ligeras imperfecciones de impresión. Fotografías con filtro de grano de película (ISO 3200 simulado). Sellos, manchas de tinta, marcas de desgaste como elementos decorativos auténticos. Círculos y formas con bordes imperfectos. Estética de impresión risográfica o litografía vintage.",
    "niches": [
      "Marcas de alimentación artesanal y slow food",
      "Wellness, bienestar holístico y meditación",
      "Coaches de vida con posicionamiento humano y cálido",
      "Creadores de contenido con estética indie y auténtica"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de alimentación artesanal y slow food",
    "msdSpecs": {
      "paletteNote": "Epilogue / Apercu",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Noise texture overlay (0.05 opacity),",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#C4956A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "009",
    "code": "EST-009",
    "name": "CYBERPUNK",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Distopía tech de alto contraste. Negro absoluto (#000000) como base universal. Acentos exclusivamente en: Verde Matrix (#00FF41), Rosa Neón (#FF2D78), o Cian Eléctrico (#00FFFF). Bordes con 'clip-path' en esquinas cortadas a 45° para simular paneles de sci-fi. Textura de scanlines horizontales finas (opacity 0.05). Fuentes monoespaciadas para todos los labels y datos numéricos. HUD elements: barras de progreso, coordenadas, crosshairs. Efectos de glow en elementos de acento: text-shadow 0 0 10px #00FF41. Tipografía principal: SPACE_GROTESK Bold.",
    "niches": [
      "Gaming, crypto",
      "blockchain, startups de tecnología"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Gaming, crypto/blockchain, startups de tecnología",
    "msdSpecs": {
      "paletteNote": "Gaming, Crypto, Tech Startups, Cybersecurity",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Green terminal (#00FF00), black BG, scanlines,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#0D0D0D",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF2D78",
      "accentSecondary": "#00FFFF",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #FF2D78",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "010",
    "code": "EST-010",
    "name": "DARK MODE OLED",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€197-€697",
    "minPriceEur": 197,
    "prompt": "Pureza extrema del dark mode. Fondo #000000 absoluto sin compromiso. Separación de elementos SOLO mediante: (1) Líneas de 1px en #1A1A1A, (2) Surface cards en #0D0D0D, (3) Variaciones de 5% en luminosidad. Texto: #FFFFFF para primario, #A0A0A0 para secundario, #606060 para terciario. Acento único en color vibrante máxima saturación (S:100%, L:60%). Fotografías con saturación aumentada al 130%. Iconografía en línea fina de 1.5px. Sin fondos en cards — solo borders sutiles.",
    "niches": [
      "Apps premium, finanzas, herramientas para desarrolladores"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Apps premium, finanzas, herramientas para desarrolladores",
    "msdSpecs": {
      "paletteNote": "Inter / SF Pro",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Pure #000000 on #FFFFFF, high contrast UI,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#0D0D0D",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#606060",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #60606033",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "011",
    "code": "EST-011",
    "name": "RETRO-FUTURISM / SYNTHWAVE",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€797",
    "minPriceEur": 297,
    "prompt": "El futuro que los años 80 imaginaron. Fondo: degradado vertical de #0D0221 (negro) a #2D0B6B (púrpura profundo). Cuadrícula de perspectiva (rejilla) en color rosa/neón hacia el horizonte. Sol geométrico de rayas horizontales degradadas en naranja y rosa. Siluetas de palmeras y ciudades en negro sólido. Tipografías retro con bordes de neón simulados (doble capa: color oscuro detrás + color brillante encima). Efectos VHS: líneas de scanline, chromatic aberration sutil (RGB shift 2-3px). Estética de cassette y arcade.",
    "niches": [
      "Música, entretenimiento, eventos, marcas de cultura pop"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Música, entretenimiento, eventos, marcas de cultura pop",
    "msdSpecs": {
      "paletteNote": "Entertainment, Music, Retro Brands, Events",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Solid black, psychedelic curves, 70s revival,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#0D0221",
      "surface": "#0D0221",
      "card": "#2D0B6B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#7B2FBE",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #7B2FBE33",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "012",
    "code": "EST-012",
    "name": "EDITORIAL HIGH FASHION",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Alta costura aplicada al diseño editorial. Márgenes asimétricos gigantes (exterior: 80-120px, interior: 40px). Una sola imagen impactante ocupa ⅔ de la página a sangre. El texto se integra en la composición como elemento visual, no como información separada. Tipografía serif de alta calidad en escalas dramáticas: display en 120pt, running text en 9pt. Numeral de página tipografiado como elemento artístico. Pull quotes en 36pt con fuente de display diferente. El espacio en blanco no es vacío — es silencio intencional.",
    "niches": [
      "Consultoría premium",
      "Coaches de alto nivel",
      "Luxury brands"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Consultoría premium / Coaches de alto nivel / Luxury brands",
    "msdSpecs": {
      "paletteNote": "Vogue / Didot",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "High contrast serif, massive negative space,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "013",
    "code": "EST-013",
    "name": "Y2K DIGITAL OPTIMISM",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€197-€597",
    "minPriceEur": 197,
    "prompt": "Euforia digital de fin de siglo. Superficies con texturas tipo plástico brillante (gradiente shiny). Botones en píldora con gradiente de brillo central. Colores: Cian (#00CFFF), Rosa Bubblegum (#FF69B4), Lima (#CCFF00), Naranja #FF6B00. Tipografías tipo burbuja con relleno de color y stroke blanco. Elementos de decoración: estrellas de 4 puntas, destellos, formas de pantalla CRT. Cursores animados, efectos de loading bar. Estética de CD-ROM, pantallas de carga de Windows XP, AIM chat.",
    "niches": [
      "Marcas de moda joven",
      "Música pop",
      "Social media creators"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Marcas de moda joven / Música pop / Social media creators",
    "msdSpecs": {
      "paletteNote": "Youth Brands, Fashion, Social Media, Music",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Acid green (#00FF00), chrome, glossy 3D,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#FF6B00",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "014",
    "code": "EST-014",
    "name": "DUOTONE IMPACT",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€797",
    "minPriceEur": 297,
    "prompt": "Restricción cromática como superpoder visual. Solo DOS colores en toda la composición — ninguno más bajo ningún concepto. Las fotografías pasan por filtro duotono: sombras en Color A, luces en Color B. Combinaciones poderosas: Azul Marino + Naranja, Verde Bosque + Crema, Borgoña + Dorado, Negro + Rojo Señal. La restricción crea identidad visual inmediatamente reconocible. Tramas y texturas en el color principal para añadir profundidad sin salir de la paleta. Iconografía en el color de acento.",
    "niches": [
      "Marcas con identidad fuerte",
      "Materiales de conferencia",
      ""
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Marcas con identidad fuerte / Materiales de conferencia /",
    "msdSpecs": {
      "paletteNote": "Impact / Druk",
      "typographyNote": "Fraunces + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "High saturation duotone images (Red/Cyan),",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "015",
    "code": "EST-015",
    "name": "MONOCHROMATIC DEPTH",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€197-€597",
    "minPriceEur": 197,
    "prompt": "Infinidad expresiva dentro de un solo tono. Seleccionar un color base vibrante (Ej. Azul #2563EB). Derivar toda la paleta: 50: #EFF6FF / 100: #DBEAFE / 200: #BFDBFE / 300: #93C5FD / 500: #3B82F6 / 700: #1D4ED8 / 900: #1E3A8A. La jerarquía se construye exclusivamente por variación de saturación y brillo. Fondos en el tono 50-100. Cards en blanco puro. Accents en tono 500-700. CTAs en tono 900. Sin colores externos. Fotografías con tinte del mismo tono (CSS filter hue-rotate).",
    "niches": [
      "Productos de marca única",
      "Documentos corporativos"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Productos de marca única / Documentos corporativos",
    "msdSpecs": {
      "paletteNote": "Single-Brand Documents, Corporate Reports, Minimalist Brands",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Single color palette (Black + 1 Mono),",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#EFF6FF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#1E3A8A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "016",
    "code": "EST-016",
    "name": "PASTEL GOTH CONTRAST",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "Alta",
    "difficulty": "Media",
    "ticketRange": "€197-€597",
    "minPriceEur": 197,
    "prompt": "Dualidad dulce-agresiva. Fondos en pasteles lechosos: lavanda (#E8D5F5), menta (#D5EFE8), melocotón (#FDE8D5). Sobre estos fondos suaves: títulos en negro #000000 absoluto en peso Black (900) de 80-120pt con stroke negro adicional de 2px. Borders en negro sólido de 3-4px en todos los contenedores. Iconografía ilustrada: cráneos kawaii, rosas con espinas, nubes con ojos. La tensión entre dulzura y dureza ES el estilo. Stickers y stamps negros sobre los colores pastel.",
    "niches": [
      "Creadores jóvenes",
      "Moda alternativa",
      "Eventos culturales"
    ],
    "idealProducts": [
      "Social Media Kits",
      "Landing Pages",
      "eBooks"
    ],
    "buyerProfile": "Creadores jóvenes / Moda alternativa / Eventos culturales",
    "msdSpecs": {
      "paletteNote": "Custom Graffiti",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Neon colors, drip effects, vector spray paint,",
      "coreComponents": [
        "Hero Impact",
        "Cards Modulares",
        "CTA Focal"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#E8D5F5",
      "accentSecondary": "#00FFFF",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #E8D5F5",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "017",
    "code": "EST-017",
    "name": "Solar Punk",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Solar Punk: Frost blue (#E0F7FA), pine green (#2E7D32),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "CleanTech, Sustainable Brands, GreenTech, Future Visions",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Frost blue (#E0F7FA), pine green (#2E7D32),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#2E7D32",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "018",
    "code": "EST-018",
    "name": "Risograph Print",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Risograph Print: Limited palette (3 spot colors), grainy print,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Risograph Mono",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Limited palette (3 spot colors), grainy print,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "019",
    "code": "EST-019",
    "name": "Glass-Card Minimalism",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Glass-Card Minimalism: Ultra-thin strokes, vast white space,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Tech Brands, Premium SaaS, Corporate Kits, Apple-Adjacent",
      "typographyNote": "Outfit + Plus Jakarta Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Ultra-thin strokes, vast white space,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "020",
    "code": "EST-020",
    "name": "Memphis Milano",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Memphis Milano: Fun, bright primary colors, blob shapes,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Circular / Spinn",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fun, bright primary colors, blob shapes,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "021",
    "code": "EST-021",
    "name": "Brutalist Luxury",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Brutalist Luxury: Blueprint grid BG, cyan lines, technical data,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Real Estate Premium, Construction, Architecture, Industrial",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Blueprint grid BG, cyan lines, technical data,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#07162B",
      "surface": "#0B213F",
      "card": "#0F2B52",
      "text": "#F0F7FF",
      "mutedText": "#93C5FD",
      "accent": "#38BDF8",
      "accentSecondary": "#FBBF24",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #38BDF8",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "022",
    "code": "EST-022",
    "name": "Bio-Futurism",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Bio-Futurism: Scientific precision, lab green (#00FF00),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Lab Mono / IBM Plex",
      "typographyNote": "Barlow Condensed + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Scientific precision, lab green (#00FF00),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "023",
    "code": "EST-023",
    "name": "Glitch Art Pro",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Glitch Art Pro: Acid gradients, mesh gradient BGs, warp text,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Tech Disruption, Digital Art, Music, Experimental",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Acid gradients, mesh gradient BGs, warp text,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "024",
    "code": "EST-024",
    "name": "Dark Academia Digital",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Dark Academia Digital: Classical book layout, justified text,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Literata / Mercury",
      "typographyNote": "Manrope + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Classical book layout, justified text,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#38BDF8",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "025",
    "code": "EST-025",
    "name": "Neo-Nomad",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Neo-Nomad: Topographic contour lines, adventure palette,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Travel, Outdoor, Adventure Brands, Exploration",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Topographic contour lines, adventure palette,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "026",
    "code": "EST-026",
    "name": "Abstract 3D Surreal",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Abstract 3D Surreal: Dark mode keynote aesthetic, #000000 BG,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "SF Pro / Inter",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Dark mode keynote aesthetic, #000000 BG,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#38BDF8",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "027",
    "code": "EST-027",
    "name": "Neubrutalism",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Neubrutalism: #000000 borders (3px), #FF5C00 accent,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Startups, Tech Decks, Web Products, Bold Communications",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "#000000 borders (3px), #FF5C00 accent,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#FF5C00",
      "accentSecondary": "#2563EB",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "028",
    "code": "EST-028",
    "name": "Bauhaus Modernism",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🟡 Moderada",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Bauhaus Modernism: Primary: #E31C25 (Bauhaus Red),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Futura / Avenir",
      "typographyNote": "Outfit + Public Sans",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Primary: #E31C25 (Bauhaus Red),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F4F4F5",
      "card": "#FAFAFA",
      "text": "#09090B",
      "mutedText": "#52525B",
      "accent": "#DC2626",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "029",
    "code": "EST-029",
    "name": "Japandi",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 5,
    "exclusivity": "🟡 Moderada",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Japandi: Zen palette: #E8E4DE, #1A1A1A, accent #C4956A,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Wellness Brands, Minimal Luxury, Spa/Hospitality, Calm Products",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Zen palette: #E8E4DE, #1A1A1A, accent #C4956A,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#C4956A",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "030",
    "code": "EST-030",
    "name": "Acid Graphics / Rave",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Acid Graphics / Rave: Cyberpunk neon: #FF00FF, #00FFFF on #0D0D0D,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Eurostile / Orbit",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Cyberpunk neon: #FF00FF, #00FFFF on #0D0D0D,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#0D0D0D",
      "surface": "#0D0D0D",
      "card": "#FF00FF",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF00FF",
      "accentSecondary": "#00FFFF",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #FF00FF",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "031",
    "code": "EST-031",
    "name": "Corporate Memphis",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🟡 Moderada",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Corporate Memphis: Friendly corporate: #4A90D9 accent,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Corporate Comms, HR, Internal Comms, Friendly B2B",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Friendly corporate: #4A90D9 accent,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "032",
    "code": "EST-032",
    "name": "Vaporwave Surrealism",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Vaporwave Surrealism: Vintage music: Aged paper (#F4E4BC),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "GT Walsheim /",
      "typographyNote": "Outfit + Plus Jakarta Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Vintage music: Aged paper (#F4E4BC),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "glass"
    }
  },
  {
    "id": "033",
    "code": "EST-033",
    "name": "Barroco Digital Max",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Barroco Digital Max: Maximal luxury: Gold foil (#D4AF37) effect,",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Luxury Events, Palace Hotels, Premium Fashion, Heritage Brands",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Maximal luxury: Gold foil (#D4AF37) effect,",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "034",
    "code": "EST-034",
    "name": "Tech-Noir Industrial",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Tech-Noir Industrial: Industrial: #1C1C1C, rust orange (#C65D07),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "DIN / Akzidenz",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Industrial: #1C1C1C, rust orange (#C65D07),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#1C1C1C",
      "surface": "#1C1C1C",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#C65D07",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #C65D0733",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "035",
    "code": "EST-035",
    "name": "New Eco / Botanical",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual New Eco / Botanical: Sustainable: Forest green (#2D5A27),",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "Sustainable Luxury, Organic Brands, Green Premium, Wellness",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Sustainable: Forest green (#2D5A27),",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "036",
    "code": "EST-036",
    "name": "Holographic Iridescent",
    "collection": "Base (001-050)",
    "category": "Vanguardia y Nicho",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Sistema visual Holographic Iridescent: Estética diferenciada lista para productos digitales, kits de marca y presentaciones editoriales.",
    "niches": [
      "Creadores",
      "Branding",
      "Presentaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Social Kits",
      "Decks"
    ],
    "buyerProfile": "Emprendedores digitales y agencias boutique",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917",
      "typographyNote": "Outfit + Plus Jakarta Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Estética Holographic Iridescent",
      "coreComponents": [
        "Portada",
        "Grid de Valor",
        "Sistema Visual"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "glass"
    }
  },
  {
    "id": "037",
    "code": "EST-037",
    "name": "ARCHITECTURAL BLUEPRINT",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "Planos arquitectónicos como estética de alto diseño profesional. Fondo en azul prusiano profundo (#003153) o azul blueprint clásico (#1B3A6B). Líneas de contenido en blanco puro o amarillo plomo (#F5E642) con grosor variable: 0.5px (auxiliares), 1px (secundarias) 2px (primarias). Elementos gráficos: cotas de dimensión con flechas de flecha fina, círculos de referencia numerados, tramas de relleno técnico (hatch patterns), notas técnicas en tipografía monoespaciada. Grid de cuadrícula técnica de fondo en azul ligeramente más claro (opacity 0.15). Texto en uppercase y en fuente técnica estricta. Cada página parece un plano de ingeniería de alta complejidad. Sellos de aprobación y cartuchos técnicos en esquinas. Numeración de revisión visible.",
    "niches": [
      "Consultoría de estrategia y arquitectura de negocio",
      "Firmas de arquitectura, ingeniería y construcción",
      "Presentaciones de metodologías y frameworks técnicos",
      "Startups deeptech e industriales"
    ],
    "idealProducts": [
      "Metodologías propietarias",
      "Blueprints estratégicos",
      "SOPs",
      "Presentaciones de consultoría de nivel C-Suite"
    ],
    "buyerProfile": "Consultoría de estrategia y arquitectura de negocio",
    "msdSpecs": {
      "paletteNote": "#0A0A0A / #FF4500 / #F8FAFC",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie blueprint · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0A0A",
      "surface": "#0A0A0A",
      "card": "#2C1810",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF4500",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "038",
    "code": "EST-038",
    "name": "INTERIOR LUXURY EDITORIAL",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€697-€1,997",
    "minPriceEur": 697,
    "prompt": "Estética de revista de interiorismo de lujo (AD, Wallpaper*, Elle Decor) aplicada a documentos digitales. Fotografías de interiores lujosos a página completa como fondos de sección. Paleta basada en materiales nobles: crema lino (#F5EDD6), topo cálido (#9E8E7E), verde salvia (#7A9E7E), terracota pulida (#C4724B), negro carbón (#1A1A1A). Tipografía serif elegante con ligaduras activas. Números de capítulo en formato romano (I, II, III) en gran escala. Líneas ornamentales finas como separadores. Pull quotes en cursiva italic a gran escala. El lujo está en el control y el ritmo visual, no en la decoración. Márgenes generosos. Un color de acento atrevido (verde esmeralda, azul cobalto) como único contraste.",
    "niches": [
      "Agencias y estudios de interiorismo y diseño de espacios",
      "Marcas de lifestyle, hogar y decoración premium",
      "Coaches y consultores de alto standing con marca personal",
      "Portfolios de fotógrafos de arquitectura y estilo de vida"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Agencias y estudios de interiorismo y diseño de espacios",
    "msdSpecs": {
      "paletteNote": "#1A1A1A / #C4724B / #F8FAFC",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie editorial · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#C4724B",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "039",
    "code": "EST-039",
    "name": "KINETIC TYPOGRAPHY SYSTEM",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€597-€1,497",
    "minPriceEur": 597,
    "prompt": "El tipo en movimiento congelado. Tipografía como único elemento visual — sin imágenes, sin ilustraciones, sin iconos. El texto ocupa diferentes ángulos (0°, 45°, -30°, 90°) creando composición dinámica. Palabras clave en 200-300pt dominan la página. Texto de relleno en 8pt crea textura visual de fondo. Mezcla de pesos en la misma familia: Thin y Black en la misma línea. Letras individuales como elementos gráficos a escala de página completa. Texto cortado por el borde del documento intencionalmente. Color: Máximo 2 colores. El tipo ES el diseño, no lo contiene. Versiones: (A) Serif dramático, (B) Sans ultra-bold, (C) Mixed.",
    "niches": [
      "Agencias creativas y estudios de diseño de vanguardia",
      "Marcas de moda y lujo con identidad tipográfica fuerte",
      "Portadas de publicaciones y manifiestos de marca",
      "Materiales de conferencias para industrias creativas"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Agencias creativas y estudios de diseño de vanguardia",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie flat · Radio 8px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "040",
    "code": "EST-040",
    "name": "VARIABLE FONT EXPRESSIONISM",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 3,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€797-€1,997",
    "minPriceEur": 797,
    "prompt": "Tipografía variable como expresión de datos. Usando fuentes variables (Variable Fonts), el peso y ancho del tipo cambia en función del valor que representa. Ejemplo: una barra de gráfico expresada como texto que se hace más grueso cuanto mayor es el valor. Títulos con variaciones de peso dentro de la misma palabra: 'RESULT' donde cada letra tiene un peso diferente según datos. Condensado extremo para información densa, ultra-expandido para conceptos de amplitud. La variación tipográfica comunica información adicional más allá del texto. Paleta muy restringida: fondo blanco o negro, tipo en color variable según intensidad.",
    "niches": [
      "Data visualization y dashboards de información",
      "Informes anuales para empresas de comunicación",
      "Agencias de diseño que quieren diferenciación técnica máxima"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Data visualization y dashboards de información",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie flat · Radio 8px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "041",
    "code": "EST-041",
    "name": "WABI-SABI DIGITAL",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "La perfección de lo imperfecto — filosofía japonesa wabi-sabi aplicada al diseño digital. La imperfección es intencionada y constituye el lujo. Formas: asimetría deliberada, círculos no perfectos (dibujados a mano digitalizado), líneas con variación de grosor orgánica. Paleta: colores de tierra cocida, ceniza, musgo, arena húmeda, piedra, té matcha oscuro. Texturas: papel de arroz escaneado, cerámica con grietas, madera envejecida. Espacios vacíos no como ausencia sino como MA (間) — espacio negativo con significado activo. Tipografía: caligrafía japonesa digitalizada mezclada con serif occidental clásico. Composición radialmente asimétrica. Nunca perfección geométrica. Las marcas de pincel y la textura del papel son los elementos decorativos.",
    "niches": [
      "Retiros de meditación, yoga y mindfulness de alto nivel",
      "Gastronomía japonesa, fusión asiática y restauración premium",
      "Terapeutas, coaches holísticos y profesionales del bienestar",
      "Marcas de cerámica, artesanía y diseño de producto físico"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Retiros de meditación, yoga y mindfulness de alto nivel",
    "msdSpecs": {
      "paletteNote": "#F2EDE4 / #4A3F35 / #2C2420",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie organic · Radio 14px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F2EDE4",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#2C2420",
      "mutedText": "#52525B",
      "accent": "#4A3F35",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "042",
    "code": "EST-042",
    "name": "BIOPHILIC LUXURY",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "La naturaleza como principio organizador del lujo contemporáneo. Inspirado en el diseño biofílico de los hoteles Six Senses y espacios como el Amazon HQ2 Spheres. Fondos en fotografías macro ultra-detalladas de elementos naturales: sección transversal de madera, patrones de hoja en contraluz, cristales minerales. Paleta: Verde esmeralda profundo (#1B4332), tierra rica (#6B4F3A), crema hueso (#F5F0E8), negro musgo (#1A1F1A), dorado natural (#C9A96E). La geometría imita la naturaleza: ángulos de Fibonacci, espirales áureas, patrones de crecimiento. Tipografía serif refinada con tracking amplio para transmitir calma y amplitud. Las ilustraciones botánicas de trazo ink son los únicos elementos decorativos — nunca iconos genéricos. Cada página respira.",
    "niches": [
      "Wellness resorts, spas y retiros de salud de 5 estrellas",
      "Marcas de suplementos, nutrición y salud premium",
      "Arquitectura sostenible y diseño de interiores biofílico",
      "Coaches de longevidad, antiaging y medicina integrativa"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Wellness resorts, spas y retiros de salud de 5 estrellas",
    "msdSpecs": {
      "paletteNote": "#1A1F1A / #6B4F3A / #F8FAFC",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie editorial · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1F1A",
      "surface": "#1A1F1A",
      "card": "#1B4332",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#6B4F3A",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "043",
    "code": "EST-043",
    "name": "MINERAL & CRYSTALLINE",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,297",
    "minPriceEur": 497,
    "prompt": "Geometría natural de los cristales y minerales como sistema de diseño. Las formas geométricas no son elegidas arbitrariamente — imitan estructuras cristalinas reales: hexágonos del cuarzo, triángulos del diamante, romboedros de la calcita. Fotografías macro de cristales y geodos como fondos de sección. Paleta derivada de minerales reales: amatista (#9B59B6), malaquita (#27AE60 oscuro), lapislázuli (#1B4F8A), cornalina (#E67E22), obsidiana (#1A1A1A). Líneas de faceta: bordes en gradiente simulando caras de cristal pulido. Efectos de luz refractada en bordes de elementos — prism effect. Tipografía geométrica de ángulos definidos que complementa la naturaleza cristalina.",
    "niches": [
      "Joyería y accesorios de lujo",
      "Terapias alternativas, cristaloterapia y bienestar espiritual",
      "Marcas de skincare y cosmética premium",
      "Portfolios de fotógrafos de naturaleza y ciencia"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Joyería y accesorios de lujo",
    "msdSpecs": {
      "paletteNote": "#000000 / #6C3483 / #F8FAFC",
      "typographyNote": "Manrope (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie metallic · Radio 6px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#1A0833",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#6C3483",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "044",
    "code": "EST-044",
    "name": "DATA NOIR",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€697-€1,997",
    "minPriceEur": 697,
    "prompt": "La información como arte oscuro. Inspirado en los mapas de John Snow, el diseño de información de Neri Oxman y los dashboards de Bloomberg Terminal. Fondo negro absoluto. Los datos brillan solos sobre el fondo oscuro — cada número, cada línea de gráfico, cada dato es fuente de luz propia. Líneas de datos en gradiente de color frío a cálido según magnitud. Clusters de puntos de datos como constelaciones. Tipografía monoespaciada en todos los valores numéricos. Gráficos de línea, scatter plots y heat maps como elementos visuales principales — no decorativos. La complejidad de los datos es la belleza. Guías visuales de lectura en blanco muy delgado. Leyendas precisas y completas. Cada visualización cuenta una historia específica sin texto explicativo adicional.",
    "niches": [
      "Firmas de inversión y hedge funds (reportes de cartera)",
      "Consultoras de datos, analytics y business intelligence",
      "Startups de fintech, proptech y deep tech",
      "Reportes anuales de empresas tecnológicas"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Firmas de inversión y hedge funds (reportes de cartera)",
    "msdSpecs": {
      "paletteNote": "#000000 / #FF4444 / #F8FAFC",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie neon · Radio 4px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#050508",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF4444",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF444433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "045",
    "code": "EST-045",
    "name": "CARTOGRAPHIC / MAP-INSPIRED",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "Cartografía histórica y topografía moderna como lenguaje visual. Fondos con mapas topográficos de curvas de nivel en colores desaturados (verde oliva → marrón → crema según altitud). Elementos decorativos de cartografía histórica: rosas de los vientos ornamentadas, escalas de distancia, cartuchos de leyenda con bordes barrocos. Tipografía de mapa: serif condensada en uppercase para topónimos, italic para elementos de agua. Líneas de latitud/longitud como grid estructural. Versión moderna: mapas vectoriales minimalistas en una paleta de 2 colores con información superpuesta como pins y rutas. Versión vintage: papel amarillento, tinta sepia, bordes envejecidos. El mapa como metáfora de navegación estratégica y exploración.",
    "niches": [
      "Consultoría de expansión geográfica y mercados globales",
      "Turismo premium, expediciones y aventura de lujo",
      "Startups de logística, supply chain y geolocalización",
      "Educación de geografía, historia y ciencias sociales"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Consultoría de expansión geográfica y mercados globales",
    "msdSpecs": {
      "paletteNote": "#07162B / #8B6914 / #F0F7FF",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie blueprint · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#07162B",
      "surface": "#0B213F",
      "card": "#0F2B52",
      "text": "#F0F7FF",
      "mutedText": "#93C5FD",
      "accent": "#8B6914",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "046",
    "code": "EST-046",
    "name": "SCIENTIFIC PRECISION",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟠 Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "El rigor científico como identidad estética. Inspirado en publicaciones de Nature, Scientific American y los infogramas de NASA. Fondo blanco de laboratorio (#FAFAFA). Diagramas técnicos: anatomías detalladas, esquemas moleculares, diagramas de flujo científico, gráficos estadísticos con error bars y intervalos de confianza. Tipografía: sans-serif en tamaño pequeño y preciso (9-10pt body). Notas al pie de página en 7pt. Referencias y bibliografía visible. Colores: Azul ciencia (#0277BD), naranja hallazgo (#FF6F00), verde dato (#2E7D32), rojo alerta (#C62828). Cada elemento tiene propósito funcional — sin decoración superflua. Las figuras y tablas tienen números de referencia. El diseño transmite certeza, rigor y autoridad intelectual.",
    "niches": [
      "Ciencias de la salud: médicos, nutricionistas, fisioterapeutas",
      "Consultoras de I+D e innovación",
      "Whitepapers y reportes técnicos de alto nivel",
      "Formación médica y materiales para profesionales de salud"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Ciencias de la salud: médicos, nutricionistas, fisioterapeutas",
    "msdSpecs": {
      "paletteNote": "#FAFAFA / #C62828 / #111318",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie blueprint · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAFAFA",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#C62828",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "047",
    "code": "EST-047",
    "name": "DE STIJL / NEO-MONDRIAN",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€397-€1,097",
    "minPriceEur": 397,
    "prompt": "El movimiento De Stijl de Mondrian llevado al siglo XXI. Grid de líneas negras gruesas (3-5px) de grosor variable dividiendo el espacio en rectángulos de proporción áurea. Colores: exclusivamente los primarios puros — Rojo (#FF0000), Azul (#0000FF), Amarillo (#FFFF00) — más Blanco y Negro. Solo el 20-30% de los rectángulos reciben color; el resto permanece en blanco. Versión Neo: añadir un cuarto color contemporáneo (turquesa, magenta) para modernizar. El contenido (texto, datos) se ubica en los rectángulos blancos. Las líneas de la cuadrícula son el elemento visual dominante. Tipografía universal sans-serif — Futura o INTER Bold. Resultado: diseño de reconocimiento inmediato y altísima memorabilidad visual. Funciona en cualquier escala.",
    "niches": [
      "Empresas de arquitectura y diseño industrial",
      "Museos, galerías y espacios culturales",
      "Marcas con herencia histórica en diseño (muebles, moda)",
      "Material educativo sobre arte y diseño gráfico"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de arquitectura y diseño industrial",
    "msdSpecs": {
      "paletteNote": "#000000 / #FFFF00 / #F8FAFC",
      "typographyNote": "Outfit (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Superficie geometric · Radio 0px · Borde 2px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#0000FF",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FFFF00",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "048",
    "code": "EST-048",
    "name": "ART DECO RENAISSANCE",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€697-€2,497",
    "minPriceEur": 697,
    "prompt": "La era dorada de los años 20 reimaginada con tecnología digital del siglo XXI. Paleta: Negro ónix (#0A0A0A), Dorado champán (#C9A84C), Marfil antiguo (#F2EDD7), Esmeralda (#046A38), Bermellón (#C41E3A). Patrones geométricos: abanicos escalonados, rayos de sol, chevrones, hexágonos concéntricos. Líneas paralelas muy finas en dorado creando tramas decorativas. Tipografía: serif condensada geométrica en mayúsculas con tracking muy amplio (+200-400). Bordes ornamentales con motivos geométricos repetitivos. Elementos arquitectónicos: columnas estilizadas, frisos geométricos, capiteles simplificados. La simetría perfecta es obligatoria. Efectos de lámina dorada (foil effect) simulados con gradiente lineal: #C9A84C → #F5E199 → #C9A84C. Opulencia geométrica.",
    "niches": [
      "Hoteles, restaurantes y experiencias gastronómicas de lujo",
      "Marcas de joyería, relojes y accesorios premium",
      "Despachos de abogados y firmas financieras de tradición",
      "Eventos de gala, bodas y celebraciones de alto standing"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Hoteles, restaurantes y experiencias gastronómicas de lujo",
    "msdSpecs": {
      "paletteNote": "#0A0A0A / #C41E3A / #F8FAFC",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie organic · Radio 14px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0A0A",
      "surface": "#0A0A0A",
      "card": "#C41E3A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#C41E3A",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "049",
    "code": "EST-049",
    "name": "CONSTRUCTIVISM DIGITAL",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Constructivismo ruso de los años 20 reinventado para el presente. Composición dinámica diagonal dominante: eje principal a 45°. Formas geométricas simples (triángulos, círculos, rectángulos) ensambladas como piezas de una máquina. Colores: Rojo revolución (#CC0000), Negro (#000000), Blanco (#FFFFFF) y opcionalmente Ocre (#CC8800). Tipografía en diagonal siguiendo el eje del diseño. Contraste violento de escala: elementos enormes junto a diminutos. Fotografías o siluetas con alto contraste integradas geométricamente. El diseño transmite movimiento, energía y propósito. Barras de progreso y elementos de conteo como herramientas visuales primarias. Versión contemporánea: rojo → cualquier color de acento intenso. La energía estructural permanece.",
    "niches": [
      "Industrias de manufactura y producción industrial",
      "Sindicatos, organizaciones sociales y movimientos",
      "Marcas deportivas y de fitness de alto rendimiento",
      "Agencias de publicidad y comunicación de vanguardia"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Industrias de manufactura y producción industrial",
    "msdSpecs": {
      "paletteNote": "#000000 / #CC8800 / #F8FAFC",
      "typographyNote": "Outfit (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Superficie geometric · Radio 0px · Borde 2px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#CC8800",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "050",
    "code": "EST-050",
    "name": "UKIYO-E DIGITAL FUSION",
    "collection": "Base (001-050)",
    "category": "Sistema Base",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Woodblock printing japonés del periodo Edo fusionado con diseño digital contemporáneo. Las ilustraciones siguen las convenciones del ukiyo-e: líneas de contorno gruesas en negro con colores planos dentro, sin sombras tridimensionales convencionales, perspectiva isométrica japonesa (sin punto de fuga occidental). Patrones: olas de Hokusai, flores de cerezo, nubes en espiral, montañas estilizadas. Paleta de tintas históricas: Bermellón (#CB4154), Azul Hiroshige (#1B4F8A), Ocre (#C8860A), Verde Veronés (#7BA28E), Negro sumi (#1A1A1A). El contenido informativo moderno se integra en composiciones ukiyo-e. Ejemplo: un diagrama de proceso presentado como rollo de pergamino ilustrado. Kanjis decorativos como elementos gráficos de peso visual.",
    "niches": [
      "Cultura japonesa: restaurantes, viajes, productos japoneses",
      "Marcas de lujo con herencia y narrativa de artesanía",
      "Agencias de diseño que buscan posicionamiento de vanguardia",
      "Colecciones especiales y ediciones limitadas"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Cultura japonesa: restaurantes, viajes, productos japoneses",
    "msdSpecs": {
      "paletteNote": "#1A1A1A / #1B4F8A / #F8FAFC",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie organic · Radio 14px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#1B4F8A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#1B4F8A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "051",
    "code": "EST-051",
    "name": "QUANTUM INTERFACE",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€697-€2,497",
    "minPriceEur": 697,
    "prompt": "La interfaz del futuro cuántico. Fondo: negro espacial con partículas de datos en movimiento congelado (puntos de luz de 0.5-2px en dispersión aleatoria). Las conexiones entre datos se visualizan como líneas de energía cuántica: gradiente de #00FFFF → #7B2FBE de grosor variable (0.5-2px). Esferas de datos (orbs) flotantes con glow. Grids en perspectiva curva simulando curvatura del espacio. Tipografía: monoespaciada para todos los datos cuánticos, sans-serif ultra-ligera para texto editorial. Efectos de superposición cuántica: elementos que parecen existir en múltiples estados simultáneamente (translucidez superpuesta). Paleta: #000005 / #00FFFF / #7B2FBE / #FF00FF / #FFFFFF. Cada elemento de datos tiene una 'probabilidad' visual asociada.",
    "niches": [
      "Empresas de computación cuántica y física avanzada",
      "Deep tech, AI research y machine learning",
      "Fondos de inversión en tecnología de frontera",
      "Conferencias y eventos de tecnología de nivel mundial"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de computación cuántica y física avanzada",
    "msdSpecs": {
      "paletteNote": "#000005 / #FF00FF / #F8FAFC",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie neon · Radio 4px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000005",
      "surface": "#000005",
      "card": "#FF00FF",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF00FF",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF00FF33",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "052",
    "code": "EST-052",
    "name": "SOLARPUNK FUTURE CITY",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "El futuro optimista que queremos construir. Arquitectura vertical cubierta de vegetación exuberante, paneles solares dorados, turbinas de viento orgánicas. Paleta: Verde vibrante (#4CAF50), Dorado solar (#FFD700), Cian cielo (#00BCD4), Blanco nube (#F5F5F5), Tierra fértil (#795548). Ilustraciones de cities futuras con biodiversidad integrada — aves en rascacielos, jardines en azoteas, agua corriente limpia. Motivos Art Nouveau digitales: curvas orgánicas que imitan crecimiento vegetal. Las estructuras tecnológicas y la naturaleza son indistinguibles. Tipografía: orgánica, curvada, inspirada en art nouveau — pero legible y moderna. Iconografía de energía renovable, circularidad y comunidad como elementos visuales recurrentes. El diseño transmite esperanza técnica y utopía alcanzable.",
    "niches": [
      "Empresas de energía renovable y cleantech",
      "ONGs y organizaciones de impacto social y ambiental",
      "Marcas de consumo responsable y economía circular",
      "Arquitectura y urbanismo sostenible"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de energía renovable y cleantech",
    "msdSpecs": {
      "paletteNote": "#F5F5F5 / #795548 / #111318",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie brutal · Radio 4px · Borde 3px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5F5F5",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#795548",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "053",
    "code": "EST-053",
    "name": "NEURAL NETWORK AESTHETIC",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Las redes neuronales artificiales como metáfora visual de inteligencia y conexión. Visualización de grafos: nodos circulares de diferentes tamaños conectados por aristas de grosor variable (mayor grosor = mayor peso sináptico). Nodos de entrada en #4FC3F7, ocultos en #AB47BC, de salida en #FF7043. Fondo oscuro #0A0A1A. Las conexiones entre ideas en el documento se visualizan como el grafo — no como bullet points. Los clusters de información se agrupan como capas de la red neuronal. Datos numéricos en las conexiones indicando la 'fuerza' de la relación. Gradiente de activación en los nodos según importancia. La arquitectura del documento refleja la arquitectura de la red neuronal que representa. Tipografía tech-sans sin serifas ni adornos.",
    "niches": [
      "Empresas de IA, machine learning y data science",
      "Investigación académica en neurociencia y cognición",
      "Plataformas de edtech y learning technologies",
      "Consultoras de transformación digital con IA"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de IA, machine learning y data science",
    "msdSpecs": {
      "paletteNote": "#0A0E17 / #4FC3F7 / #F8FAFC",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie flat · Radio 8px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4FC3F7",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "054",
    "code": "EST-054",
    "name": "CONCRETE POETRY",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "El brutalismo arquitectónico de Le Corbusier como lenguaje de diseño editorial. Fondos en texturas fotorrealistas de hormigón pulido, escaneado y tratado. Tres variaciones de hormigón: (A) Hormigón crudo gris medio con agregado visible, (B) Hormigón pulido oscuro casi negro con reflexión sutil, (C) Hormigón blanco con impronta de encofrado de madera. Tipografía: serif monumental en blanco puro sobre gris oscuro, o negro grueso sobre concreto claro. El texto parece grabado o fundido en el material. Sin colores — solo el color del material. Excepto: UN acento metálico (acero corten #B7410E o acero galvanizado #C0C0C0). El diseño parece construido, no diseñado.",
    "niches": [
      "Arquitectura, ingeniería civil y construcción premium",
      "Fotografía de arquitectura y espacios industriales",
      "Marcas masculinas de alto poder en sectores tradicionales",
      "Materiales de conferencia para industrias manufactureras"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Arquitectura, ingeniería civil y construcción premium",
    "msdSpecs": {
      "paletteNote": "Black/Gold/White",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Minimalist luxury, 100px margins, thin gold",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#2A2825",
      "surface": "#2A2825",
      "card": "#484440",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#484440",
      "accentSecondary": "#8B0000",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #484440",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "055",
    "code": "EST-055",
    "name": "OXIDIZED METAL PATINA",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,297",
    "minPriceEur": 497,
    "prompt": "El tiempo y la oxidación como proceso de belleza. Texturas de metales en diferentes estados de pátina: (A) Cobre oxidado con verdigris turquesa-verde, (B) Acero corten naranja-marrón, (C) Bronce envejecido con zonas oscuras y doradas, (D) Latón con manchas de corrosión azulada. Las texturas son fotografías escaneadas de metal real — no vectores. Sobre estas texturas: tipografía serif clásica de alta calidad en peso muy ligero, casi transparente, dejando que la textura domine. Elementos: remaches, soldaduras, placas de metal con texto grabado. El lujo del tiempo y la artesanía. Colores: los del metal real (no interpretados) más blanco y negro puro para texto.",
    "niches": [
      "Marcas de whisky, cerveza artesanal y destilados premium",
      "Joyería y accesorios de materiales no convencionales",
      "Interiorismo industrial chic y decoración de espacios",
      "Marcas de fabricación, ingeniería y manufacturas de lujo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de whisky, cerveza artesanal y destilados premium",
    "msdSpecs": {
      "paletteNote": "Cream/Brown/Gold",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Old master painting aesthetic, chiaroscuro",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "056",
    "code": "EST-056",
    "name": "TERRAZZO & MICRO-PATTERN",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "El terrazzo milanés como sistema de diseño gráfico. Fondos con patrones de terrazzo generados vectorialmente: confeti de formas irregulares (chips) en colores de la paleta de marca distribuidos aleatoriamente en un fondo de color base. Tamaños de chips: variados de 4px a 32px. Colores de chips: 4-6 colores de la paleta en diferentes proporciones. Versiones: (A) Clásica — fondo blanco con chips en colores de marca, (B) Oscura — fondo negro con chips en colores vibrantes, (C) Pastel — toda la paleta en tonos suaves. El patrón como imagen de fondo se combina con áreas de color sólido donde va el contenido. Cards blancas o sólidas sobre el terrazzo. Tipografía limpia que contrasta con la riqueza del fondo.",
    "niches": [
      "Marcas de decoración del hogar y muebles de diseño",
      "Restaurantes de autor y espacios gastronómicos modernos",
      "Moda y complementos con identidad visual fuerte",
      "Planificadores y materiales de productividad premium"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de decoración del hogar y muebles de diseño",
    "msdSpecs": {
      "paletteNote": "CMYK process colors",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "True print simulation, halftone dots, crop",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "057",
    "code": "EST-057",
    "name": "GRAPHIC NOVEL EDITORIAL",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "El lenguaje visual de la novela gráfica aplicado a documentos profesionales. Las páginas se dividen en paneles de diferentes tamaños como en un cómic — cada panel contiene una idea. Paneles: bordes negros de 2-3px, arranque de página con panel dominante (splash panel) de ¾ de página. Ilustraciones vectoriales de alto contraste en estilo line art con áreas de tinta sólida. Bocadillos de diálogo para citas y testimonios. Cajas de narrador en color para contexto. Onomatopeyas tipográficas como elementos visuales para datos impactantes (¡97%! ¡3X!). Paleta limitada: 2-3 colores planos + negro + blanco. Tipografía: Comic-style legible (no cliché) combinada con sans-serif limpia para datos. El documento cuenta una historia — literalmente.",
    "niches": [
      "Materiales educativos y de formación para jóvenes adultos",
      "Startups que quieren diferenciarse radicalmente en su pitch",
      "Agencias creativas con posicionamiento disruptivo",
      "Brands de entretenimiento, gaming y cultura pop"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Materiales educativos y de formación para jóvenes adultos",
    "msdSpecs": {
      "paletteNote": "Black/White/Red",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Comic book style, halftone shading, speech",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "058",
    "code": "EST-058",
    "name": "MOVIE POSTER IMPACT",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "La gramática visual del cartel cinematográfico aplicada a productos digitales. Composición vertical dominada por una imagen central de alto impacto (fotografía o ilustración) tratada con efectos de color dramáticos. Iluminación: luz focal desde arriba creando dramáticas sombras en el tercio inferior. Título en la parte superior o inferior en tipografía de display de alto impacto. Subtítulo en tracking amplio. Créditos en la parte inferior en fuente pequeña monoespaciada como las acreditaciones de cine. Variaciones: (A) Noir — alto contraste, blanco y negro + rojo, (B) Épico — gradientes dramáticos de cielo, (C) Indie — ilustración flat con tipografía artesanal. Estrellas de crítica, fechas de lanzamiento y premios como elementos de credibilidad.",
    "niches": [
      "Lanzamientos de productos y cursos con narrativa épica",
      "Libros, podcasts y contenido con posicionamiento fuerte",
      "Eventos, conferencias y masterminds de impacto",
      "Programas de coaching con transformación dramática de resultado"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Lanzamientos de productos y cursos con narrativa épica",
    "msdSpecs": {
      "paletteNote": "Cinematic widescreen",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "21:9 aspect ratio, film grain, letterbox,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #06B6D433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "059",
    "code": "EST-059",
    "name": "ANCIENT CODEX REVIVAL",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Los manuscritos iluminados medievales reimaginados para el documento ejecutivo del siglo XXI. Fondos en pergamino envejecido con textura visible. Letras capitulares ornamentadas al inicio de cada sección — intricados diseños de filigrana vectorial. Bordes de página con marcos ornamentales: entrelazados celtas, vides medievales o motivos góticos. Paleta de iluminación: Azul ultramar (#003087), Rojo bermellón (#CC2200), Dorado hoja (#D4AF37), Verde verdigris (#3D8B8B), Blanco pergamino (#F5EDD7). Tipografía: Uncial/Blackletter para títulos + serif clásico legible para cuerpo de texto. Elementos de sello de lacre y cordón decorativo. El conocimiento antiguo como garantía de autoridad. Citas en latín o idioma antiguo como ornamento tipográfico.",
    "niches": [
      "Despachos de abogados de tradición centenaria",
      "Instituciones académicas y universidades de prestigio",
      "Organizaciones fraternales, logias y sociedades profesionales",
      "Libros y metodologías con autoridad histórica y atemporal"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Despachos de abogados de tradición centenaria",
    "msdSpecs": {
      "paletteNote": "Sepia/Vellum/Ink",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Ancient manuscript replication, drop caps,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#003087",
      "mutedText": "#52525B",
      "accent": "#CC2200",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "060",
    "code": "EST-060",
    "name": "DEEP SPACE OBSERVATORY",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "La inmensidad del universo como contexto para el conocimiento humano. Fondos: imágenes del Hubble/James Webb procesadas como texturas de fondo — nebulosas, galaxias, campos estelares en colores procesados científicamente. Paleta cósmica: Negro espacio (#000005), Azul nebulosa (#0B2A6B), Púrpura cósmico (#3D0B6B), Rosa nebular (#FF6B9D), Dorado estelar (#FFD700), Blanco estelar (#F8F8FF). Las constelaciones como sistemas de navegación del documento — los puntos de datos se conectan como estrellas. Tipografía científica ultra-ligera en blanco sobre oscuridad. Datos numéricos en escala épica — 1 BILLÓN representado en la misma escala que la distancia interestelar. La perspectiva cósmica da profundidad al contenido humano.",
    "niches": [
      "Empresas espaciales, aeroespaciales y satelitales",
      "Startups con visión de impacto global o civilizacional",
      "Ciencia y educación en astronomía y física",
      "Marcas con narrative de grandiosidad y escala universal"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas espaciales, aeroespaciales y satelitales",
    "msdSpecs": {
      "paletteNote": "Deep space blue/",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "NASA imagery aesthetic, celestial objects,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000005",
      "surface": "#000005",
      "card": "#3D0B6B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF6B9D",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "061",
    "code": "EST-061",
    "name": "AURORA BOREALIS GRADIENT",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "La aurora boreal como sistema de gradiente premium. Fondos con gradientes multi-color que simulan la aurora: Verde #00FF7F → Cian #00CED1 → Azul #1E90FF → Púrpura #8A2BE2 → Rosa #FF69B4. El gradiente fluye verticalmente con curvas suaves, no líneas perfectas — ondulaciones como la aurora real. Fondo base oscuro: negro (#000005) o azul marino profundo (#020B18) donde la aurora aparece. Encima del gradiente: contenido en blanco puro o tarjetas de cristal semitransparentes. La intensidad del gradiente varía: secciones con aurora vibrante para contenido clave, zonas más oscuras para descanso visual. Estrellas como micro-puntos blancos en el fondo oscuro (noise circular, no ruido aleatorio). Tipografía ultra-ligera para no competir con la luz del fondo.",
    "niches": [
      "Turismo nórdico y experiencias de naturaleza premium",
      "Wellness, meditación y experiencias de expansión de consciencia",
      "Tecnología con posicionamiento de magia e innovación",
      "Brand kits para marcas premium con identidad luminosa"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Turismo nórdico y experiencias de naturaleza premium",
    "msdSpecs": {
      "paletteNote": "Cyan/Green/Purple",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Aurora simulation, gradient mesh, particle",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000005",
      "surface": "#000005",
      "card": "#020B18",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8A2BE2",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "062",
    "code": "EST-062",
    "name": "AFROFUTURISM DIGITAL",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "El futuro africano que la ciencia ficción ignoró — ahora creado. Fusión de patrones textiles africanos tradicionales (kente, kanga, adinkra) con estética de ciencia ficción futurista. Paleta: Ocre dorado (#D4A017), Terracota rica (#8B4513), Verde esmeralda (#046A38), Morado profundo (#4A0E8F), Negro ébano (#1A0A00), Dorado bronce (#CD7F32). Patrones adinkra (símbolos akan) usados como elementos de diseño y fondo. Tipografía: serif bold africana digital + sans-serif futurista. Fotografías o ilustraciones de personas negras en contextos de alta tecnología y poder. Elementos de joyería tradicional africana como ornamentos gráficos. La tecnología no niega la cultura — la amplifica y celebra.",
    "niches": [
      "Marcas fundadas por emprendedores africanos o de la diáspora",
      "Organizaciones de impacto en África y comunidades globales",
      "Industrias creativas afrodiaspóricas: música, moda, arte",
      "Tech hubs y aceleradoras en mercados africanos emergentes"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas fundadas por emprendedores africanos o de la diáspora",
    "msdSpecs": {
      "paletteNote": "Sunset gradient",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Golden hour warmth, lens flare, atmospheric",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A0A00",
      "surface": "#1A0A00",
      "card": "#4A0E8F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8B4513",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "063",
    "code": "EST-063",
    "name": "LATIN HEAT MAXIMALISM",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "La energía visual de Latinoamérica en su máxima expresión. Influencias: azulejos portugueses, arte mexicano de Oaxaca, carteles cubanos, arquitectura Art Déco de Buenos Aires, tropicalismo brasileño. Paleta: Magenta intenso (#FF006E), Amarillo sol (#FFBE0B), Verde selva (#2DC653), Azul añil (#3A0CA3), Naranja cerámica (#FB5607). Patrones: flores grandes estilizadas, hojas tropicales, azulejos geométricos, mariposas. Tipografía: grotesca display bold con mucha expresión + scripts de caligrafía. Composición densa — el espacio vacío se considera desperdicio. Fotografía: colores oversaturados, personas en movimiento, comida vibrante. El calor visual es la comunicación. Celebración de la abundancia visual como valor cultural.",
    "niches": [
      "Marcas de alimentos, bebidas y restauración latinoamericana",
      "Turismo en Latinoamérica y el Caribe",
      "Moda, música y cultura popular hispana global",
      "Marcas que buscan diferenciación por autenticidad cultural"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de alimentos, bebidas y restauración latinoamericana",
    "msdSpecs": {
      "paletteNote": "Warm tropical",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Latin heat, fiesta colors, hand-painted look,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#FF006E",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "064",
    "code": "EST-064",
    "name": "CHROMOTHERAPY DESIGN",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟡 Media",
    "ticketRange": "€397-€1,097",
    "minPriceEur": 397,
    "prompt": "El color como medicina — diseño terapéutico basado en la psicología del color y la cromoterapia científica. Cada sección del documento recibe el color que corresponde a su función psicológica: Rojo (#CC0000) para urgencia y acción, Naranja (#FF6600) para creatividad y energía, Amarillo (#FFD700) para claridad mental, Verde (#2ECC71) para calma y crecimiento, Azul (#2980B9) para confianza y profundidad, Violeta (#8E44AD) para intuición y espiritualidad. El layout permanece constante — solo el color de cada sección cambia según su intención. Fondos en versiones muy desaturadas del color principal de la sección (tint 10-15%). El diseño cura y energiza por su cromatismo intencional. Tipografía neutra que no compite con el color.",
    "niches": [
      "Profesionales de salud y psicología",
      "Coaches de bienestar y programas de transformación personal",
      "Materiales educativos y de aprendizaje basados en neurociencia",
      "Marcas de wellness, yoga y meditación"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Profesionales de salud y psicología",
    "msdSpecs": {
      "paletteNote": "Pastel rainbow",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Color therapy, chakra alignment, soft glow,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#CC0000",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "065",
    "code": "EST-065",
    "name": "FROSTED NORDIC MINIMALISM",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🟡 Media",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "El silencio visual de Escandinavia en enero. Paleta de invierno nórdico: Blanco nieve (#FAFCFF), Gris hielo (#E8ECF4), Azul polar (#B8C8E4), Azul fjord (#4A7FAE), Azul ártico profundo (#1A3A5C), Negro carbón (#1A1A24). Fondos con texturas de escarcha o hielo fotorrealistas en opacity muy baja. Tipografía ultra-light (peso 100-200) con tracking amplio — el tipo respira como el aire frío. Fotografías: paisajes nevados, arquitectura nórdica, luz de invierno difusa. Los elementos UI parecen de vidrio esmerilado con escarcha. El espacio en blanco es la estrella — cada elemento existe en perfecta soledad. Iconografía de línea ultra-fina (0.75px). Calidad percibida: lo más premium del diseño escandinavo.",
    "niches": [
      "Marcas de skincare y cosmética premium del norte de Europa",
      "Tecnología y gadgets de alta gama con diseño de producto",
      "Consultoras con posicionamiento de precisión y calidad",
      "Wellness, spa y retiros de silencio premium"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Marcas de skincare y cosmética premium del norte de Europa",
    "msdSpecs": {
      "paletteNote": "Ice blue/White",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Scandinavian frost, snow texture, crisp air,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A24",
      "surface": "#1A1A24",
      "card": "#1A3A5C",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4A7FAE",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "066",
    "code": "EST-066",
    "name": "MATHEMATICAL BEAUTY",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 4,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Las matemáticas como sistema de diseño visual supremo. Las composiciones siguen la Sección Áurea (φ=1.618) estrictamente. La espiral de Fibonacci determina el tamaño y posición de cada elemento. Fórmulas matemáticas famosas se usan como elementos tipográficos decorativos: E=mc², ∑, π, ∞, √. Ecuaciones escritas en LaTeX renderizado como imágenes de alta calidad. Gráficas de funciones matemáticas (sinusoidal, exponencial, logarítmica) como elementos gráficos de fondo. Fractales como patrones decorativos. Paleta derivada de física: espectro visible del arcoíris para categorías o negro científico para máxima seriedad. El diseño demuestra que la belleza y la precisión son la misma cosa.",
    "niches": [
      "Fintech, quantitative trading y fondos algorítmicos",
      "Educación STEM y materiales de matemáticas avanzadas",
      "Ingeniería, física y ciencias exactas",
      "Plataformas de data science y análisis cuantitativo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Fintech, quantitative trading y fondos algorítmicos",
    "msdSpecs": {
      "paletteNote": "Black/White/Gold",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Mathematical precision, golden ratio grids,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "067",
    "code": "EST-067",
    "name": "ISOMETRIC WORLD-BUILDING",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "🔴 Muy Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Mundos isométricos como sistema de visualización de información. Proyección isométrica a 30° estricta. Edificios, ciudades y ecosistemas en miniatura 3D plano representan sistemas de negocio, procesos y arquitecturas complejas. Cada elemento del sistema es un 'edificio' en la ciudad isométrica. Las conexiones entre elementos son calles y carreteras. Los datos fluyen como vehículos. Paleta: limitada a 4-6 colores perfectamente coordinados. Estilo: flat con las 3 faces del isométrico en valores de claridad distintos (top: 100%, right: 80%, left: 60%). Sombras en offset isométrico exacto. Personajes diminutos (8-12px de alto) en las escenas para dar escala. El mundo representado tiene su propia lógica interna — explorable e inmersivo.",
    "niches": [
      "Plataformas SaaS y productos de software (explicación visual)",
      "Logística, supply chain y operaciones complejas",
      "Smart cities, urbanismo y servicios municipales",
      "Materiales educativos STEM y ciencias de la computación"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Plataformas SaaS y productos de software (explicación visual)",
    "msdSpecs": {
      "paletteNote": "Isometric pastel",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "3D city building, axonometric projection,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "068",
    "code": "EST-068",
    "name": "PRIVATE MEMBERS CLUB",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€997-€2,997",
    "minPriceEur": 997,
    "prompt": "El diseño de los clubes privados más exclusivos del mundo — Soho House, 1 Hotel, The Arts Club. Paleta: Verde Hunter (#355E3B), Cognac (#9B4722), Crema marfil (#F5ECD7), Negro carbón (#1A1A1A), Dorado antiguo (#B8860B). Texturas: cuero genuino escaneado, madera de caoba con veta visible, lino natural. Tipografía serif de alta casta con ligaduras tipográficas activas. Monogramas y emblemas como elementos de identidad. Reglas y líneas ornamentales en dorado muy fino. El diseño nunca grita su exclusividad — la susurra. Abundante espacio en blanco como señal de precio. Números de membresía, fechas fundacionales, lemas en latín. La pertenencia es el lujo. El acceso es la promesa.",
    "niches": [
      "Programas de membresía premium y masterminds de élite",
      "Gestión de patrimonio y family offices",
      "Clubes de golf, polo y deportes de élite",
      "Bufetes de abogados y firmas notariales de prestigio"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Programas de membresía premium y masterminds de élite",
    "msdSpecs": {
      "paletteNote": "Mahogany/Gold",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Private club aesthetic, leather texture,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#355E3B",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "069",
    "code": "EST-069",
    "name": "HAUTE COUTURE RUNWAY",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€797-€2,497",
    "minPriceEur": 797,
    "prompt": "El diseño de Chanel, Dior y Balenciaga trasladado al documento digital. El máximo del lujo francés: blanco absoluto y negro absoluto como únicos colores (plus UN acento de temporada). Fotografías de producto o personas en posición de poder, sobreexpuestas o con alto contraste. Tipografía: combinación icónica de sans-serif geométrica clean + cursiva italiana. Espaciado entre letras en display: 0.4-0.6em — el tipo respira. El texto de cuerpo: muy pequeño (8-9pt) pero perfectamente legible. Números: texto de precios o cifras en tamaño monumental (200pt). La escasez de información en cada página ES el lujo. Sin iconos. Sin decoraciones. Solo tipo, imagen y espacio.",
    "niches": [
      "Alta moda, ready-to-wear de lujo y accesorios premium",
      "Cosméticos y perfumería de lujo",
      "Colecciones de arte y subastas",
      "Servicios ultra-premium de cualquier sector"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Alta moda, ready-to-wear de lujo y accesorios premium",
    "msdSpecs": {
      "paletteNote": "Minimal high",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fashion week runway, extreme whitespace,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "070",
    "code": "EST-070",
    "name": "SOVEREIGN WEALTH REPORT",
    "collection": "Premium (051-086)",
    "category": "Sistema Premium",
    "commercialRating": 5,
    "exclusivity": "🔴 Excepcional",
    "difficulty": "🟠 Alta",
    "ticketRange": "€997-€3,497",
    "minPriceEur": 997,
    "prompt": "Los informes de los fondos soberanos más grandes del mundo — GIC Singapore, ADIA Abu Dhabi, Norges Bank — como referente de autoridad financiera máxima. Paleta: Azul noche (#0A1628), Azul royal (#1B4F8A), Dorado institucional (#C9A84C), Gris platino (#8C9BAB), Blanco (#FFFFFF). Cuadrículas financieras de alta precisión: tablas con padding exacto, líneas de separación finas, cabeceras en azul institucional. Gráficos: líneas de tendencia, distribuciones de activos en círculo premium. Tipografía: serif condensada para display + sans-serif de alta legibilidad para datos. Cada página transmite billones en gestión. La sobriedad es el mensaje. La precisión es la identidad. El azul profundo es la garantía de confianza institucional máxima.",
    "niches": [
      "Gestión de activos e inversión institucional",
      "Banca privada y wealth management",
      "Fondos de inversión, PE y VC de nivel institucional",
      "Reportes anuales de empresas del Fortune 500"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Gestión de activos e inversión institucional",
    "msdSpecs": {
      "paletteNote": "Navy/Gold/Cream",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Sovereign wealth report, institutional",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#0A1628",
      "mutedText": "#52525B",
      "accent": "#1B4F8A",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "071",
    "code": "EST-071",
    "name": "PIXEL ART REVIVAL",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€197-€697",
    "minPriceEur": 197,
    "prompt": "Retro gaming de 8-32 bits aplicado a docs profesionales. Archival quality, library aesthetic, justified",
    "niches": [
      "Gaming",
      "Crypto"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Gaming/Crypto",
    "msdSpecs": {
      "paletteNote": "Vellum/Sepia/Black",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Archival quality, library aesthetic, justified",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#F5EBD6",
      "surface": "#EADBC0",
      "card": "#FBF5E8",
      "text": "#291D12",
      "mutedText": "#6B523A",
      "accent": "#8B1E1E",
      "accentSecondary": "#B4832C",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "072",
    "code": "EST-072",
    "name": "HYPERCOLOR MAXIMALISM",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Colores 100% saturación en todas las superficies. Cyberpunk advertising, holographic type, heavy",
    "niches": [
      "Marcas jóvenes y atrevidas"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Marcas jóvenes y atrevidas",
    "msdSpecs": {
      "paletteNote": "Neon/Black/Glass",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Cyberpunk advertising, holographic type, heavy",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#050608",
      "surface": "#0C0F14",
      "card": "#121721",
      "text": "#F0FDF4",
      "mutedText": "#86EFAC",
      "accent": "#00FF41",
      "accentSecondary": "#00FFFF",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #00FF41",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "073",
    "code": "EST-073",
    "name": "MONASTIC MINIMALISM",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "Inspirado en tipografía monástica y diseño de manuscritos abstractos. Automotive luxury, metallic gradients, speed",
    "niches": [
      "Consultoría premium y educación superior"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Consultoría premium y educación superior",
    "msdSpecs": {
      "paletteNote": "Silver/Blue/Black",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Automotive luxury, metallic gradients, speed",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "074",
    "code": "EST-074",
    "name": "STREET ART ELEVATED",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "Graffiti y street art con producción de agencia. Artisan craft, hand-made texture, stamp effect,",
    "niches": [
      "Cultura urbana y entretenimiento"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Cultura urbana y entretenimiento",
    "msdSpecs": {
      "paletteNote": "Cream/Teal/Copper",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Artisan craft, hand-made texture, stamp effect,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "075",
    "code": "EST-075",
    "name": "CLINICAL WHITE SPACE",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "Minimalismo extremo inspirado en diseño médico. High-end audio, glossy surfaces, VU meters,",
    "niches": [
      "Salud",
      "ciencia y tech avanzado"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Salud, ciencia y tech avanzado",
    "msdSpecs": {
      "paletteNote": "Black/Chrome/Red",
      "typographyNote": "Manrope + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "High-end audio, glossy surfaces, VU meters,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "076",
    "code": "EST-076",
    "name": "NEON GRID DIGITAL",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "Alta",
    "ticketRange": "€297-€997",
    "minPriceEur": 297,
    "prompt": "Cuadrículas neón sobre fondo negro — Matrix/TRON. Yachting luxury, maritime flags, compass",
    "niches": [
      "Gaming",
      "crypto y fintech"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Gaming, crypto y fintech",
    "msdSpecs": {
      "paletteNote": "Navy/Gold/White",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Yachting luxury, maritime flags, compass",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#07162B",
      "surface": "#0B213F",
      "card": "#0F2B52",
      "text": "#F0F7FF",
      "mutedText": "#93C5FD",
      "accent": "#38BDF8",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #38BDF833",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "077",
    "code": "EST-077",
    "name": "TROPICAL MODERNISM",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "Motivos tropicales de alto diseño — no kitsch. Brutalist architecture, concrete texture, bold",
    "niches": [
      "Turismo",
      "food y lifestyle"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Turismo, food y lifestyle",
    "msdSpecs": {
      "paletteNote": "Black/White/Raw",
      "typographyNote": "Bricolage Grotesque + Manrope",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Brutalist architecture, concrete texture, bold",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "#09090B",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #09090B",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "078",
    "code": "EST-078",
    "name": "OSSUARY / VANITAS DARK",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 3,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "Memento mori estético — lujo de lo macabro culto. Beauty editorial, soft focus, skin tone",
    "niches": [
      "Filosofía",
      "arte y moda oscura"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Filosofía, arte y moda oscura",
    "msdSpecs": {
      "paletteNote": "Pastel/Slate/White",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Beauty editorial, soft focus, skin tone",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "079",
    "code": "EST-079",
    "name": "OPTICAL ILLUSION DESIGN",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,097",
    "minPriceEur": 397,
    "prompt": "Ilusiones ópticas como sistema de diseño funcional. Desert landscape, vast horizons, topographic",
    "niches": [
      "Innovación y marcas de impacto"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Innovación y marcas de impacto",
    "msdSpecs": {
      "paletteNote": "Dust/Orange/Night",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Desert landscape, vast horizons, topographic",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "080",
    "code": "EST-080",
    "name": "STAINED GLASS DIGITAL",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "Vidrieras góticas como sistema cromático vectorial. High jewelry macro, gemstone facets, specular",
    "niches": [
      "Arte",
      "cultura y lujo narrativo"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Arte, cultura y lujo narrativo",
    "msdSpecs": {
      "paletteNote": "Silver/Ice/Black",
      "typographyNote": "Outfit + Plus Jakarta Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "High jewelry macro, gemstone facets, specular",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#38BDF8",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "081",
    "code": "EST-081",
    "name": "PHOTOGRAPHIC ESSAY",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🟠 Alta",
    "difficulty": "Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "El fotoperiodismo de Magnum como lenguaje de documento ejecutivo premium. Cafe culture, coffee stains, menu typography,",
    "niches": [
      "Consultoría de alto nivel e informes anuales"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Consultoría de alto nivel e informes anuales",
    "msdSpecs": {
      "paletteNote": "Espresso/Cream/Gold",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Cafe culture, coffee stains, menu typography,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "082",
    "code": "EST-082",
    "name": "HALFTONE REVIVAL",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🟠 Alta",
    "difficulty": "Alta",
    "ticketRange": "€297-€897",
    "minPriceEur": 297,
    "prompt": "Tramas de imprenta vintage como textura y sistema de color contemporáneo. Underground music, grid distortion, noise",
    "niches": [
      "Marcas con herencia y nostalgia"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Marcas con herencia y nostalgia",
    "msdSpecs": {
      "paletteNote": "Neon/Black/Mesh",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Underground music, grid distortion, noise",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#050608",
      "surface": "#0C0F14",
      "card": "#121721",
      "text": "#F0FDF4",
      "mutedText": "#86EFAC",
      "accent": "#00FF41",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #00FF4133",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "083",
    "code": "EST-083",
    "name": "ANALOG SIGNAL / OSCILLOSCOPE",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,097",
    "minPriceEur": 397,
    "prompt": "Señales analógicas y osciloscopio como gramática visual para datos y flows. Neo-classical revival, statue overlays, column",
    "niches": [
      "Música",
      "audio y tech industrial"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Música, audio y tech industrial",
    "msdSpecs": {
      "paletteNote": "Marble/Gold/Black",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Neo-classical revival, statue overlays, column",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "084",
    "code": "EST-084",
    "name": "MICRO-TYPOGRAPHY DENSITY",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€597-€1,997",
    "minPriceEur": 597,
    "prompt": "Densidad tipográfica extrema — el texto como textura y superficie visual. Motion design stills, speed lines, motion blur,",
    "niches": [
      "Publicaciones académicas y whitepapers"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Publicaciones académicas y whitepapers",
    "msdSpecs": {
      "paletteNote": "Kinetic/Bold/RGB",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Motion design stills, speed lines, motion blur,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "085",
    "code": "EST-085",
    "name": "ORIGAMI DIMENSIONAL",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 4,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€397-€1,197",
    "minPriceEur": 397,
    "prompt": "Papiroflexia vectorial como sistema de composición con sombras propias de papel. Light spectrum visualization, prism refraction,",
    "niches": [
      "Creatividad y diseño de producto"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Creatividad y diseño de producto",
    "msdSpecs": {
      "paletteNote": "RGB/Black/Spectrum",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Light spectrum visualization, prism refraction,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "086",
    "code": "EST-086",
    "name": "TIDAL WAVE FLUID DYNAMICS",
    "collection": "Premium (051-086)",
    "category": "Categoría Premium Avanzada",
    "commercialRating": 5,
    "exclusivity": "🔴 Excep.",
    "difficulty": "Alta",
    "ticketRange": "€497-€1,497",
    "minPriceEur": 497,
    "prompt": "Dinámica de fluidos como metáfora visual de datos y movimiento de información. Fluid simulation, organic blobs, metaballs,",
    "niches": [
      "Marcas de agua",
      "fintech y transformación"
    ],
    "idealProducts": [
      "Whitepapers",
      "Brand Systems",
      "Presentaciones Ejecutivas"
    ],
    "buyerProfile": "Marcas de agua, fintech y transformación",
    "msdSpecs": {
      "paletteNote": "Plasma/Black/Void",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fluid simulation, organic blobs, metaballs,",
      "coreComponents": [
        "Editorial Spread",
        "Tabla Técnica",
        "Sistema de Marca"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #06B6D433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "087",
    "code": "EST-087",
    "name": "LACQUER & LACQUERWARE IMPERIAL",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Superficie lacada profunda como universo visual. Fondo base: negro laca absoluto (#050002) con profundidad de 3 capas visibles: (1) Base negro absoluto, (2) Capa de laca roja translúcida (rgba(139,0,0,0.15) en zonas específicas, como brasa bajo ceniza), (3) Reflejos de luz especular extremadamente precisos: highlights blancos de 1-3px en bordes superiores de todos los elementos, simulando la reflexión de la laca real bajo luz focalizada. Decoración: motivos de maki-e (蒔絵) — arte de espolvorear polvo de oro y plata sobre laca húmeda — recreados vectorialmente como ilustraciones de extrema finura: ramas de cerezo con líneas de 0.25px en dorado (#D4AF37), grullas en vuelo en plata (#C0C0C0), olas en espiral (青海波 seigaiha) en gradiente nacarado. Tipografía: Kanji tradicionales como elementos gráficos de peso visual masivo junto a tipografía occidental serif refinada. Los títulos aparecen como si estuvieran tallados en la laca. Espaciado: monumental — cada elemento vive en su propio silencio. La profundidad es tan convincente que el ojo busca tocar la pantalla.",
    "niches": [
      "Perfil A: CEO/Fundador de empresa japonesa o con operaciones",
      "Perfil B: Consultor de lujo o wealth manager con clientela",
      "Perfil C: Firma de abogados especializada en derecho japonés",
      "Perfil D: Marca de lujo occidental que se posiciona en Asia"
    ],
    "idealProducts": [
      "Deck de inversión para transacciones Asia-Pacífico",
      "Metodología propietaria de consultoría de lujo",
      "Propuesta ejecutiva para fusiones y adquisiciones",
      "Informe de Wealth Management anual"
    ],
    "buyerProfile": "Perfil A: CEO/Fundador de empresa japonesa o con operaciones",
    "msdSpecs": {
      "paletteNote": "Luxury Japanese Brands, Premium Consultancy, Heritage Institutions",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie editorial · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#050002",
      "surface": "#050002",
      "card": "#8B0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#A8A8A8",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "088",
    "code": "EST-088",
    "name": "SOVEREIGN CARTOGRAPHY EXECUTIVE",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "Cartografía imperial del siglo XVII elevada a instrumento de estrategia del siglo XXI. Cada documento es un mapa del territorio de mercado del cliente. Fondos: pergamino de alta resolución (#F5E6C8) con aging sutil y manchas de tiempo en bordes. Sistema cartográfico completo: (1) GRATÍCULA: Líneas de latitud y longitud en tinta sepia muy fina (0.5px, opacity 0.3) como grid estructural del documento. (2) CARTUCHOS: Marcos ornamentales barrocos en las 4 esquinas con figuras alegóricas vectoriales de alta complejidad — continentes personificados, figuras de Mercurio (comercio), Minerva (estrategia), Poseidón (dominio de mercados). (3) ROSA DE LOS VIENTOS: Elemento central decorativo de 16 puntas con detalle filigrana en cada punta, en el centro de la composición. (4) LEYENDA: Cuadro de leyenda con borde elaborado y tipografía en estilo caligráfico italiano del XVI. (5) ILUMINACIONES: Miniillustraciones de naves, bestias marinas, figuras alegóricas y elementos decorativos en tinta y acuarela simulada (paleta limitada: sepia, azul ultramar, rojo bermellón, verde verdigris, dorado hoja). El contenido estratégico (datos, análisis, frameworks) se integra DENTRO de la estructura cartográfica — los competidores son 'territorios' en el mapa, las oportunidades son 'terra incognita', las estrategias son 'rutas de navegación'. La metáfora es total.",
    "niches": [
      "Firmas de consultoría estratégica global (Big 4 alternatives)",
      "Family offices con portfolio de inversiones en múltiples países",
      "Instituciones académicas de máximo prestigio (Oxford, Harvard)",
      "Think tanks y organizaciones de política global"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Firmas de consultoría estratégica global (Big 4 alternatives)",
    "msdSpecs": {
      "paletteNote": "#F5E6C8 / #CC2200 / #2C1810",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie blueprint · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5E6C8",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#2C1810",
      "mutedText": "#52525B",
      "accent": "#CC2200",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "089",
    "code": "EST-089",
    "name": "PALAZZO NOBILE RENAISSANCE",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,997 · Bundle €7,997",
    "minPriceEur": 2497,
    "prompt": "El esplendor de los palacios renacentistas italianos del siglo XV como sistema de diseño documental. Arquitectura visual basada en los principios de Alberti y Brunelleschi: proporción, simetría, armonía y orden. Estructura de página dividida en registros horizontales como las fachadas del Palazzo Rucellai. REGISTRO SUPERIOR (Timpano): Friso con motivos de candelieri — candelabros renacentistas en arabesco — separando el título de sección del cuerpo. Ejecutado en vectores de línea ultra-fina (#8B6914 sobre #F5EDD7). REGISTRO CENTRAL (Corpo): El cuerpo del documento dividido en columnas según el módulo de la columna arquitectónica. Capiteles corintios estilizados en las esquinas de cada módulo de contenido. Pilastras verticales en los márgenes. REGISTRO INFERIOR (Zoccolo): Friso inferior con series de oves, dentículos o palmetas según la sección. Numeración en números romanos esculpidos en el zoccolo. ILUMINACIONES: Miniaturas en estilo flamenco-italiano en los márgenes — escenas alegóricas de la industria del cliente: Mercado florentino → mercado del cliente, Banco Medici → institución del cliente. La historia siempre refleja el presente. LETRAS CAPITULARES VERSAL: Al inicio de cada sección, inicial iluminada de 5 líneas de altura con fondo de oro hoja y decoración de acanto estilizado.",
    "niches": [
      "Bancos privados con herencia centenaria (Rothschild, Pictet)",
      "Fundaciones artísticas y culturales de alto patrimonio",
      "Notarías y firmas legales de tradición en Europa mediterránea",
      "Instituciones religiosas con comunicación corporativa de élite"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Bancos privados con herencia centenaria (Rothschild, Pictet)",
    "msdSpecs": {
      "paletteNote": "Luxury European Brands, Heritage Hotels, Premium Fashion",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Palazzo aesthetics, Corinthian columns, oil",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#2C1810",
      "mutedText": "#52525B",
      "accent": "#8B0000",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "090",
    "code": "EST-090",
    "name": "OBSERVATORY SCIENTIFIC ATLAS",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€1,997   |  Precio Sistema Bundle: €5,997 · Bundle €5,997",
    "minPriceEur": 1997,
    "prompt": "La tradición de los atlas naturales del siglo XIX — donde cada página es simultáneamente un instrumento científico y una obra de arte — aplicada al documento ejecutivo del siglo XXI. SISTEMA DE LÁMINAS (Plates): Cada página de datos se presenta como una 'lámina científica' numerada (PLATE I, PLATE II...) con: → Número de lámina en cobre grabado simulado → Marco ornamental científico-victoriano (instrumentos de medición, brújulas, telescopios, microscopios estilizados) → Leyenda científica formal al pie con tipografía condensada → Escala de referencia como en los atlas reales ILUSTRACIONES CIENTÍFICAS: Los datos se presentan como ilustraciones de historia natural: → Gráficos de barras como especímenes botánicos catalogados → Datos de mercado como mapas geológicos estratificados → Competidores como taxonomía de especies (genus, species) → Oportunidades de mercado como 'terra incognita' en el atlas",
    "niches": [
      "Institutos de investigación y think tanks científicos",
      "Universidades Ivy League y Russell Group en comunicación externa",
      "Museos de ciencia natural en su comunicación corporativa",
      "Farmacéuticas y biotecnológicas que quieren comunicar rigor"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Institutos de investigación y think tanks científicos",
    "msdSpecs": {
      "paletteNote": "Night Sky/White",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Observatory aesthetic, star charts, constellation",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#4A7FAE",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "091",
    "code": "EST-091",
    "name": "GRAND HOTEL LOBBY LUXURY",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐 EXTREMA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,997 · Bundle €6,997",
    "minPriceEur": 2297,
    "prompt": "La grandeza arquitectónica de los grandes hoteles de principios del siglo XX como lenguaje de diseño documental. La experiencia sensorial de entrar en el lobby del Ritz — el mármol, el dorado, los arreglos florales de altura, la luz de las arañas de cristal — traducida a experiencia visual en cada página. MÁRMOL DIGITAL: Secciones de fondo en mármol fotorrealista de alta resolución. Variedades según función del contenido: → Statuario blanco (#F5F5F0 con venas grises): secciones de introducción y contexto (luz, bienvenida) → Marquina negro (#1A1A1A con vetas doradas): secciones de datos críticos y conclusiones (peso, autoridad) → Emperador rosado (#C4956A con vetas oscuras): secciones de recomendaciones (calidez, decisión) ORNAMENTACIÓN DE LOBBY: → Molduras arquitectónicas: frisos en planta, cornisas de sección, rosetas de techo vectoriales en cada encabezado de sección → Araña de cristal: ilustración central en páginas de portada como elemento visual de máxima prestancia → Monograma del hotel: Iniciales del cliente en medallón dorado en la esquina superior derecha de cada página → Suelo de tarsia: Patrón de mármol geométrico en pie de página ILUMINACIÓN INTERIOR: Todo el diseño está iluminado como si la luz viniera de lámparas de pie y arañas — fuentes de luz cálidas y suaves creando gradientes de #FFFEF0 (cálido) a #F0F0F8 (sombra fría)",
    "niches": [
      "Cadenas hoteleras de lujo en comunicación corporativa",
      "Agencias de viajes de lujo y concierge services",
      "Private equity en sector hospitality y real estate premium",
      "Consultoras especializadas en luxury brand management"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Cadenas hoteleras de lujo en comunicación corporativa",
    "msdSpecs": {
      "paletteNote": "Luxury Hospitality, Premium Real Estate, Private Clubs",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Grand hotel lobby, chandelier sparkle, checkered",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#4A0E3A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8B6914",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "092",
    "code": "EST-092",
    "name": "MASTER ILLUMINATED MANUSCRIPT 2.0",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€3,997   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3997,
    "prompt": "El arte de la iluminación medieval en su máxima expresión — reinterpretado con tecnología vectorial contemporánea de vanguardia. La distancia entre un manuscrito iluminado medieval y un documento PDF es solo tecnológica — la intención de magnificencia es idéntica. ARQUITECTURA DE PÁGINA: → Texto en dos columnas con intercolumnio ornamentado → Márgenes de 30% del ancho con decoración de páginas marginales → Cada doble página como composición independiente completa SISTEMA DE ILUMINACIÓN COMPLETA: TIER 1 — PÁGINAS DE ALFOMBRA (Full carpet pages): Páginas completas de ornamentación geométrica y entrelazada sin texto — usadas como separadores entre secciones mayores. Patrones: entrelazados celtas, lacerías islámicas, redes de Kells. Colores: los 6 colores históricos de la iluminación. TIER 2 — LETRAS HISTORIALES (Historiated initials): Letras capitulares de ¼ de página que contienen escenas narrativas relacionadas con el contenido de la sección. Ejemplo: La 'E' de 'Estrategia' contiene una escena de batalla táctica medieval actualizada. TIER 3 — DRÔLERIES MARGINALES: Las figuras grotescas y lúdicas de los márgenes medievales reinterpretadas como datos visuales y anotaciones del margen. Los competidores del mercado representados como bestias del bestiario. Las oportunidades como ángeles en el margen superior. TIER 4 — ORO HOJA DIGITAL: Simulación hiperrealista de oro hoja (gold leaf) con: → Textura de superficie rugosa de hoja (micro-noise dorado) → Variaciones de reflexión según ángulo (multi-stop gradient) → Bordes de mordiente visible donde el oro toca el pergamino\" COLORES HISTÓRICOS EXACTOS DE ILUMINACIÓN: ├── #003087 — Azul ultramar (lapis lazuli molido) ├── #CC2200 — Bermellón (sulfuro de mercurio) ├── #D4AF37 — Oro hoja (Aurum musivum) ├── #2D5A27 — Verde verdigris (acetato de cobre) ├── #8B0045 — Púrpura tiria (hyacinthine) └── #F5EDD7 — Vitela (piel de ternero sin curtir)",
    "niches": [
      "El buyer no es una empresa — es un individuo",
      "Coleccionistas de arte y bibliofilia que también son CEO",
      "Instituciones centenarias (iglesias, órdenes, fundaciones)",
      "Editoriales de libros de arte y museos en publicaciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "El buyer no es una empresa — es un individuo",
    "msdSpecs": {
      "paletteNote": "Vellum/Gold/Lapis",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Illuminated manuscript, gold leaf (24K),",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#8B0045",
      "mutedText": "#52525B",
      "accent": "#003087",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "093",
    "code": "EST-093",
    "name": "IMPERIAL SEAL & DECREE",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,497 · Bundle €8,497",
    "minPriceEur": 2997,
    "prompt": "La gramática visual de los edictos imperiales de múltiples civilizaciones fusionada en un sistema de diseño único. ELEMENTOS DE AUTORIDAD IMPERIAL: → SELLO IMPERIAL CENTRAL: Gran sello circular de 80-120mm en el centro de portadas y páginas de conclusión. Composición concéntrica: anillo exterior con texto perimetral en latín, anillo medio con motivos heráldicos, centro con emblema personalizable del cliente. → BORDE DE DECRETO: Cada página rodeada por un marco de autoridad — no decorativo sino estructural. Cuatro tipos: A) Romano: Entrelazado de laurel y roble en relieve B) Imperial chino: Dragones en las esquinas, nubes en los lados C) Bizancio: Mosaico teselas doradas y azules D) Moderno Imperial: Abstracción geométrica de los anteriores → COLUMNAS DE TEXTO: El cuerpo del documento en una sola columna ancha centrada — como los decretos históricos. Los márgenes son tan importantes como el texto. → FIRMA Y LACRE: Al final de cada sección importante, espacio para firma con base de lacre rojo simulado (círculo de textura cera roja con impresión del sello) → PERGAMINO IMPERIAL: Fondos en pergamino de máxima calidad con aging controlado según la importancia del documento — más antigüedad = más autoridad = secciones más importantes",
    "niches": [
      "Organizaciones internacionales (ONU, UNESCO nivel comunicación)",
      "Cámaras de comercio internacionales y consulados",
      "Grandes despachos de abogados en litigación internacional",
      "Empresas con comunicación corporativa de máximo formalismo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Organizaciones internacionales (ONU, UNESCO nivel comunicación)",
    "msdSpecs": {
      "paletteNote": "Diplomatic Corps, Heritage Brands, Ceremonial Documents",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Imperial decrees, wax seal (3D effect), ribbon,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "094",
    "code": "EST-094",
    "name": "HOLOGRAPHIC VOLUMETRIC DISPLAY",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "Simulación fotorrealista de una interfaz holográfica proyectada en el espacio tridimensional — capturada en el documento como si fuera una fotografía de la proyección. Cada página parece una captura de pantalla de un sistema operativo holográfico del año 2075. SISTEMA DE PROFUNDIDAD HOLOGRÁFICA: PLANO Z-3 (más lejano): Grid de perspectiva que converge al horizonte — líneas de 0.25px en cian con opacity 0.08. Elementos 'flotando' a esta distancia: datos contextuales pequeños. PLANO Z-2 (medio): Los paneles de información principales. Contorno: 1px solid rgba(0,255,255,0.6). Fondo: rgba(0,20,40,0.4). Sombra proyectada hacia adelante: 0 0 30px rgba(0,255,255,0.3). PLANO Z-1 (primer plano): Elementos críticos de datos. Contorno: 2px solid rgba(0,255,255,0.9). Glow intenso. Borde superior con línea de escaneo activa (animación CSS si aplica). PLANO Z+1 (delante del documento): Elementos que 'salen' del plano del papel hacia el lector. Logrados mediante: Drop shadow muy grande y suave (50px) + sin borde + alta opacity. EFECTOS HOLOGRÁFICOS: → Scan line: línea horizontal de luz que 'escanea' la pantalla → Data stream: cascada de caracteres a velocidad imposible → Interference pattern: moire pattern en cian sobre zonas de datos → Focal point: blur radial desde el elemento más importante → Chromatic aberration: RGB split de 1-2px en bordes de panels",
    "niches": [
      "Empresas de realidad aumentada/virtual en comunicación corporativa",
      "Departamentos de I+D de empresas tecnológicas de frontera",
      "Presentaciones para inversores de deep tech y hardware",
      "Conferencias internacionales de tecnología (CES, Web Summit)"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de realidad aumentada/virtual en comunicación corporativa",
    "msdSpecs": {
      "paletteNote": "Hologram/Neon/Void",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Volumetric displays, floating 3D text, light",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000810",
      "surface": "#000810",
      "card": "#FF0088",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF0088",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "095",
    "code": "EST-095",
    "name": "BIOLUMINESCENT DEEP SEA",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,997 · Bundle €6,997",
    "minPriceEur": 2297,
    "prompt": "Las profundidades abisales como universo estético. La oscuridad no es ausencia — es el material de construcción. La luz es el privilegio de lo vivo. SISTEMA DE OSCURIDAD ACTIVA: Fondo: gradiente de negro marino (#000308) en la parte superior a azul abismo profundo (#020A18) en la inferior. NO es negro plano — tiene vida propia: partículas de sedimento en suspensión (puntos de #FFFFFF opacity 0.02-0.05 en posiciones aleatorias). ORGANISMOS BIOLUMINISCENTES (Elementos de datos): Cada elemento de información es un organismo lumínico: → ANGLERFISH LURE: El dato más importante de la página — orb luminoso de gradiente radial #00FF88→transparent, con extensión de 'filamento' hacia el texto relacionado → JELLYFISH NETWORKS: Los gráficos de red son medusas translúcidas con tentáculos como aristas del grafo → DINOFLAGELLATES: Los datos menores son puntos de bioluminiscencia que forman constelaciones según su relación estadística → DEEP SEA FISH SILHOUETTES: Los competidores en el mercado son siluetas oscuras que se definen por contraste GRADIENTE DE LUZ BIOLUMINISCENTE: Los organismos de luz emiten en espectros específicos: → Verde (#00FF88): Información nueva, oportunidades → Azul (#0088FF): Datos consolidados, confianza → Amarillo (#FFFF00): Alertas, puntos de atención → Rojo (#FF2200): Riesgo, amenaza, acción urgente → Violeta (#8800FF): Insights únicos, inteligencia exclusiva",
    "niches": [
      "Empresas de oceanografía, exploración submarina y offshore",
      "Organizaciones medioambientales de alto perfil (WWF corporate)",
      "Biotecnológicas especializadas en biología marina",
      "Marcas de lujo que buscan diferenciación absoluta e inesperada"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de oceanografía, exploración submarina y offshore",
    "msdSpecs": {
      "paletteNote": "Ocean Tech, Environmental, Exploration Brands",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Deep sea bioluminescence, pressure darkness,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000308",
      "surface": "#000308",
      "card": "#020A18",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF2200",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "096",
    "code": "EST-096",
    "name": "PARTICLE PHYSICS VISUALIZATION",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€1,997   |  Precio Sistema Bundle: €5,997 · Bundle €5,997",
    "minPriceEur": 1997,
    "prompt": "Física de partículas como estética visual de máxima autoridad científica. Los detectores de partículas del CERN generan imágenes de extraordinaria belleza — líneas de energía que emergen de un punto central en patrones de simetría perfecta. DETECTOR EVENT DISPLAY: La imagen central de cada portada de sección: un 'evento' de colisión de partículas donde las líneas de trayectoria representan las ideas o estrategias que emergen del 'impacto' de la propuesta. → Trayectorias hadrónicas: líneas sólidas curvas (momentum alto) → Trayectorias electrónicas: espirales apretadas (momentum bajo) → Jets de partículas: haces de líneas paralelas (flujos de datos) → Missing energy: flecha punteada en dirección opuesta a los jets ANILLOS DE DETECTOR CONCÉNTRICOS: Cada página tiene circles concéntricos de detector como fondo: → Inner tracker (más pequeño): #FF4444 (datos más calientes) → Electromagnetic calorimeter: #FF8800 (datos de energía media) → Hadronic calorimeter: #4488FF (datos de gran escala) → Muon spectrometer (más grande): #44FF88 (datos de mayor alcance) TIPOGRAFÍA CIENTÍFICA CERN: → Helvetica Neue (la fuente de física de altas energías) → Datos numéricos en notación científica (1.23×10⁶) → Unidades en itálica según convención física (GeV/c², fb⁻¹) → Incertidumbres estadísticas visibles (±1σ, ±2σ)",
    "niches": [
      "CERN, Fermilab, SLAC en comunicación externa y fundraising",
      "Laboratorios nacionales en informes de investigación",
      "Empresas de instrumentación científica y metrology",
      "Fondos de inversión deep tech que comunican a LPs científicos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "CERN, Fermilab, SLAC en comunicación externa y fundraising",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #FF4444 / #141413",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie flat · Radio 8px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#FF4444",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "097",
    "code": "EST-097",
    "name": "ALGORITHMIC GENERATIVE SYSTEM",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Sistema de diseño generativo algorítmico donde los elementos visuales se derivan matemáticamente de los datos del cliente. No hay dos documentos iguales — el diseño ES los datos. ALGORITMOS GENERATIVOS IMPLEMENTADOS: SISTEMA 1 — REACTION DIFFUSION (Turing Patterns): Patrones orgánicos que emergen de la ecuación de reacción-difusión de Alan Turing. Los parámetros del sistema (feed rate, kill rate) se derivan de los datos del cliente. Resultado: patrones únicos de lunares, rayas, laberintos o espirales según los datos. Aplicación: Fondos de sección y texturas de marca. SISTEMA 2 — FLOW FIELDS (Campo de flujo vectorial): Campo vectorial derivado de la función sin(x*y+t) donde x e y son normalizaciones de los datos financieros del cliente. Las partículas que siguen el campo crean imágenes únicas. Aplicación: Visualización de tendencias y dirección estratégica. SISTEMA 3 — VORONOI TESSELLATION: Diagrama de Voronoi donde los 'semillas' son los KPIs del cliente. El territorio de cada célula = la proporción de cada métrica. Aplicación: Market share, portfolio allocation, team structure. SISTEMA 4 — L-SYSTEMS (Lindenmayer Systems): Gramáticas formales que generan estructuras fractales de plantas. El alfabeto del L-System se define por la jerarquía organizativa del cliente. Aplicación: Organigramas, taxonomías de producto. UNIQUENESS GUARANTEE: Cada documento lleva una 'firma genética' en el footer: [SEED: 847293] — el número que generó todos los patrones visuales de ese documento específico. Irrepetible.",
    "niches": [
      "Empresas de IA y algorítmica que usan el diseño como señal",
      "Fondos quant y traders algorítmicos en comunicación de marca",
      "Laboratorios de arte digital y museos de arte contemporáneo",
      "Cualquier empresa que quiera un documento matemáticamente único"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de IA y algorítmica que usan el diseño como señal",
    "msdSpecs": {
      "paletteNote": "AI/ML Companies, Creative Tech, Algorithmic Finance",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Algorithmic art, generative grids, code snippets,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "098",
    "code": "EST-098",
    "name": "CRYOGENIC LABORATORY PROTOCOL",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€1,997   |  Precio Sistema Bundle: €5,497 · Bundle €5,497",
    "minPriceEur": 1997,
    "prompt": "La estética del laboratorio criogénico como sistema de diseño: pureza extrema, temperatura visual de frío absoluto, precisión que no admite errores. CROMÁTICA CRIOGÉNICA: Los colores del nitrógeno líquido, el helio-4 superfluido, y el vacío cuántico: → Fondo: Blanco clínico ultra-puro (#FAFCFF) — ni amarillo ni azulado — el blanco más neutro posible → Superficies de datos: Azul criogénico profundo (#0A2A4A) → Elementos de proceso: Cian de nitrógeno líquido (#00B4D8) → Alertas críticas: Amarillo advertencia (#FFD60A) — el único color cálido permitido, solo para alertas de seguridad → Texto: Negro absoluto en datos, #1A3A5C en texto editorial MATERIALES CRIOGÉNICOS SIMULADOS: → Acero inoxidable 316L: Superficies con textura de metal cepillado (gradiente lineal de líneas finas en escala de grises) → Condensación: Micro-gotas de agua simuladas en bordes de panels de datos (circles de 1-3px en blanco semi-transparente) → Vapor criogénico: Neblina de nitrógeno en bases de sección (gradiente radial de blanco translúcido desde el suelo) PROTOCOLO CIENTÍFICO ESTRICTO: → Todos los datos con unidades explícitas y precisión de decimales → Barras de error e intervalos de confianza visibles siempre → Fecha y hora de generación del documento (timestamp exacto) → Número de versión y hash de verificación de integridad",
    "niches": [
      "Empresas farmacéuticas y biotecnológicas en comunicación externa",
      "Bancos de células madre y laboratorios de medicina regenerativa",
      "Empresas de semiconductores y electrónica de precisión",
      "Agencias espaciales y empresas de propulsión avanzada"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas farmacéuticas y biotecnológicas en comunicación externa",
    "msdSpecs": {
      "paletteNote": "Cryo Blue/White",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Sub-zero aesthetics, frost particles, liquid",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A2A4A",
      "surface": "#0A2A4A",
      "card": "#1A3A5C",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#00B4D8",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "099",
    "code": "EST-099",
    "name": "ALCHEMY & TRANSMUTATION STUDIO",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "El laboratorio alquímico del Renacimiento tardío — retortas, alambiques, hornos atanores, tablas de símbolos — como sistema de diseño para documentos de transformación. SIMBOLISMO ALQUÍMICO VISUAL: Los símbolos alquímicos históricos como sistema de iconografía: → ☉ Sol (dorado): Resultado óptimo, éxito, ROI → ☽ Luna (plata): Proceso en curso, potencial → ♃ Júpiter (estaño): Expansión, crecimiento, oportunidad → ♄ Saturno (plomo): Situación actual, problema, restricción → ♂ Marte (hierro): Energía, acción, implementación → ♀ Venus (cobre): Relaciones, valor, atractivo → ☿ Mercurio (mercurio): Comunicación, velocidad, adaptación MATERIALES ALQUÍMICOS VISUALES: → Pergamino de papiro (#E8D5A3) como base documental → Tinta sepia de calamar histórica (#4A2C0A) para texto → Bordes quemados simulados en páginas de proceso crítico → Salpicaduras de ácido simuladas (manchas orgánicas) como textura → Tablas de correspondencias alquímicas como frameworks de análisis GRADIENTE DE TRANSMUTACIÓN: El color de cada página evoluciona a lo largo del documento: → Páginas 1-N: #2C2416 (oscuro, plomo, problema) → Páginas intermedias: #8B6914 (cobre, proceso) → Páginas finales: #D4AF37 (oro, resultado) La transformación visual ES la narrativa del documento.",
    "niches": [
      "Consultoras de transformación cultural y cambio organizacional",
      "Life coaches de alto nivel con posicionamiento místico-ejecutivo",
      "Programas de executive education en liderazgo transformacional",
      "Marcas de lujo con narrativa de artesanía y transformación"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Consultoras de transformación cultural y cambio organizacional",
    "msdSpecs": {
      "paletteNote": "Transformation Consulting, Alchemical Brands, Metaphysical Services",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Transmutation symbols, alembic vessels,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#E8D5A3",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#2C2416",
      "mutedText": "#52525B",
      "accent": "#4A2C0A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "100",
    "code": "EST-100",
    "name": "TOPOLOGICAL DATA MANIFOLD",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,997 · Bundle €6,997",
    "minPriceEur": 2297,
    "prompt": "Superficies topológicas matemáticas como sistema de visualización: SUPERFICIES TOPOLÓGICAS IMPLEMENTADAS: → TORO (Donut): Para datos cíclicos, procesos recurrentes, mercados con estacionalidad. Vista en proyección 3D a 30°. → CINTA DE MÖBIUS: Para paradojas de mercado, disrupciones que invierten la lógica, modelos de negocio no convencionales. → SUPERFICIE DE RIEMANN: Para funciones complejas multivariables, análisis de riesgo de múltiples dimensiones simultáneas. → KLEIN BOTTLE: Para sistemas auto-referenciales, plataformas que son a la vez producto y distribución. → HIPERCUBO (4D PROYECTADO): Para estrategias que operan en cuatro dimensiones simultáneas (tiempo, mercado, producto, cliente).",
    "niches": [
      "Fondos de inversión cuantitativa y machine learning quant",
      "Laboratorios de investigación en matemáticas aplicadas",
      "Empresas de modelado de riesgo sistémico y stress testing",
      "Consultoras de estrategia con práctica avanzada de analytics"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Fondos de inversión cuantitativa y machine learning quant",
    "msdSpecs": {
      "paletteNote": "Void/Multidimens.",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tesseract projections, hypercubes, non-euclid.",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0A14",
      "surface": "#0A0A14",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4444FF",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "101",
    "code": "EST-101",
    "name": "PHILOSOPHICAL TREATISE SYSTEM",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐 EXTREMA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,497 · Bundle €6,497",
    "minPriceEur": 2297,
    "prompt": "El tratado filosófico académico de la tradición germánica como modelo de diseño para documentos de pensamiento de alto nivel. ARQUITECTURA TIPOGRÁFICA DEL TRATADO: → Columna única de texto con ancho máximo de 65 caracteres (la anchura de lectura óptima científicamente determinada) → Tamaño de cuerpo: 11pt Garamond — el tamaño de los grandes tratados académicos de Oxford y Cambridge → Interlineado: 1.6 — espacio para la reflexión → Notas al margen: columna estrecha derecha en 8pt, 100+ notas por documento (en la tradición de los comentarios talmúdicos) → Notas al pie: numeración continua por capítulo, sin notas al final del documento (estilo alemán de footnotes) SISTEMA DE SECCIÓN FILOSÓFICA: → §1, §2, §3... — Numeración de parágrafos en estilo Wittgenstein → Sub-secciones: §1.1, §1.1.1 — árbol lógico visible → Definiciones: términos clave en negrita + definición formal → Proposiciones: numeradas, en bloque sangrado → Demostraciones: en bloque diferenciado (estilo matemático) → Corolarios: derivaciones en bloque independiente",
    "niches": [
      "Catedráticos y académicos con comunicación corporativa",
      "Think tanks de política pública y filosofía aplicada",
      "Publicaciones de filosofía empresarial y teoría de gestión",
      "Consultoras que posicionan su trabajo como pensamiento original"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Catedráticos y académicos con comunicación corporativa",
    "msdSpecs": {
      "paletteNote": "Executive Education, Philosophy Brands, Thought Leadership",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Philosophical treatise, numbered paragraphs,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#4A0E0E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8B6914",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "102",
    "code": "EST-102",
    "name": "HAUTE WATCHMAKING MECHANISM",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "El calibre de un reloj de alta complicación — tourbillon, perpetual calendar, minute repeater — como sistema visual de un documento ejecutivo de máximo nivel. ANATOMÍA DEL CALIBRE COMO DISEÑO: → PLATE (Platina): El fondo de cada página es la platina del movimiento — acero azulado o cobre daurado (Glucydur) con decoración Côtes de Genève (estrías paralelas diagonales en escala microscópica, visibles solo en zoom) y Perlage (granulado circular en superficies no visibles). → BRIDGES (Puentes): Los contenedores de datos son puentes de relojería — formas asimétricas orgánicas en acero pulido espejo sobre la platina azulada. Sus bordes biselados a 45° con anglage perfecto (bisel de 0.1mm, pulido espejo). → ENGRANAJES (Wheels): Los datos cuantitativos se presentan como ruedas dentadas en contacto — el tamaño de cada rueda es proporcional al valor que representa. → TOURBILLON: El elemento visual central de las portadas — la jaula del tourbillon girando (o congelada en su rotación) con todos sus 70+ componentes visibles en perspectiva isométrica. → ÍNDICES Y AGUJAS: Los sistemas de navegación del documento (índice, secciones, paginación) imitando los índices de hora y las agujas del reloj — precisos al milímetro. ACABADOS DE ALTA RELOJERÍA DIGITALIZADOS: → Côtes de Genève: líneas paralelas a 0.5px en diagonal 45° → Perlage: pattern de círculos superpuestos de 2px → Anglage: bisel en bordes de todos los elementos (0.5px, blanco) → Bleuissage: acero azulado #1A237E para tornillos y detalles → Rhodiage: platino brillante #E8E8F0 para superficies nobles",
    "niches": [
      "Manufactures relojeras (Richemont, Swatch Group, LVMH Watches)",
      "Distribuidores y retailers de alta relojería premium",
      "Fondos de inversión en bienes de lujo y coleccionables",
      "Cualquier marca cuya propuesta de valor sea la precisión absoluta"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Manufactures relojeras (Richemont, Swatch Group, LVMH Watches)",
    "msdSpecs": {
      "paletteNote": "#E8E8F0 / #D4AF37 / #1A237E",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie editorial · Radio 2px · Borde 1px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#E8E8F0",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#1A237E",
      "mutedText": "#52525B",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "103",
    "code": "EST-103",
    "name": "MONASTIC ORDER TYPOGRAPHY",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,997 · Bundle €6,997",
    "minPriceEur": 2297,
    "prompt": "La tipografía de los scriptorium monásticos — donde monjes pasaban décadas perfeccionando cada letra — como sistema de diseño para documentos que deben perdurar décadas. ESCRITURAS HISTÓRICAS APLICADAS: Cada variante del estilo usa una escritura histórica diferente: → VARIANTE BENEDICTINA: Caroline Minuscule (siglo IX) La escritura que estandarizó el alfabeto europeo. Limpia, regular, perfecta. Para: documentos de estrategia a largo plazo. → VARIANTE GÓTICA: Textura Quadrata (siglo XIII) La escritura de la Biblia de Gutenberg. Peso, autoridad, densidad. Para: documentos legales y reglamentarios. → VARIANTE HUMANISTA: Humanistic Minuscule (siglo XV) El origen de nuestras fuentes romanas actuales. Elegancia renaciente. Para: comunicación de liderazgo y visión. DECORACIÓN MONÁSTICA AUSTERA: → Rubricas: texto en rojo (#8B0000) para información crítica (en latín 'rubrica' = tinta roja, origen del término) → Calderón: ¶ como marca de párrafo en lugar de salto de línea → Flores de párrafo: ❧ ☙ como separadores entre secciones → Maniculas: ☞ señalando los puntos de acción más importantes → Explicit / Incipit: fórmulas de inicio y cierre de sección",
    "niches": [
      "Organizaciones religiosas en comunicación ejecutiva",
      "Editoriales académicas y presses universitarias",
      "Firmas de consultoría con posicionamiento de perennidad",
      "Fundaciones culturales y organizaciones de herencia"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Organizaciones religiosas en comunicación ejecutiva",
    "msdSpecs": {
      "paletteNote": "Religious Institutions, Academic Press, Heritage Publishing",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Monastic rules, illuminated drops, vow of",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "104",
    "code": "EST-104",
    "name": "HAUTE CUISINE PLATING SYSTEM",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "La gramática visual de la alta cocina aplicada a documentos: EL PLATO COMO PÁGINA: Cada página es un 'plato' con su propio espacio negativo generous. El contenido se 'emplata' con la misma atención al espacio vacío que un chef dedica al plato. Regla: el contenido nunca excede el 40% del espacio disponible — el resto es el 'plato' en blanco. TÉCNICAS DE EMPLATADO COMO COMPOSICIÓN: → SMEAR (Mancha): Gran mancha de color de salsa como fondo de sección — orgánica, imperfecta, artística → QUENELLE (Óvalo): Los datos se presentan en formas ovales suaves, como quenelles de mousse de alta cocina → MICRO-HERBS (Micro-hierbas): Detalles visuales pequeños a alta escala — iconografía ultra-fina como decoración final → SAUCE DOTS (Puntos de salsa): Datos menores representados como series de puntos perfectos en gradiente → TUILE (Oblea): Elementos gráficos finos y crujientes — líneas de 0.25px como la oblea de un petit four EL MENÚ DE DEGUSTACIÓN COMO ÍNDICE: El índice del documento como menú formal: → Amuse-bouche: Resumen ejecutivo de ½ página (1 bocado) → Entrée: Introducción y contexto (entrada ligera) → Poisson: Análisis de datos (plato de pescado — delicado) → Viande: La propuesta central (plato principal — sustancial) → Fromage: Consideraciones y matices (tabla de quesos) → Dessert: Conclusiones y next steps (final memorable)",
    "niches": [
      "Grupos de restauración de alta gama (Michelin 2-3 estrellas)",
      "Escuelas de cocina y gastronomía de máximo nivel",
      "Consultoras de experiencia de cliente y customer journey",
      "Marcas de lujo cuyo posicionamiento es sensorial y experiencial"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Grupos de restauración de alta gama (Michelin 2-3 estrellas)",
    "msdSpecs": {
      "paletteNote": "White/Black/Plate",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fine dining plating, negative space (70%),",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "105",
    "code": "EST-105",
    "name": "CONCERT HALL ACOUSTIC ARCHITECTURE",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€2,297   |  Precio Sistema Bundle: €6,997 · Bundle €6,997",
    "minPriceEur": 2297,
    "prompt": "La arquitectura acústica como metáfora de diseño de información: SECCIÓN TRANSVERSAL DE LA SALA: El layout de cada página basado en la sección transversal de una sala de conciertos: → ESCENARIO: Zona focal superior donde va la información crítica → PLATEA: Zona central principal para el contenido primario → PALCOS: Columnas laterales para notas y datos secundarios → GALERÍA: Banda inferior para referencias y paginación VISUALIZACIÓN ACÚSTICA: → Las ondas sonoras como sistema gráfico: ondas concéntricas desde el punto focal del mensaje principal → Reverberación: el eco visual de la información importante — repetición con decaimiento (opacity 100%→50%→25%→12%→0%) → Frecuencias: datos representados en espectrograma visual (frecuencia en X, tiempo en Y, intensidad en color) → Silencio: los silencios musicales como espacios en blanco de dimensión calculada — no vacío sino pausa intencional MATERIALES ACÚSTICOS: → Madera de cerezo oscura (paneles reflectores): #3C1414 → Terciopelo rojo de butacas: #8B0000 → Dorado de ornamentación: #C9A84C → Mármol de foyer: #F5F5F0 con vetas grises",
    "niches": [
      "Orquestas filarmónicas y fundaciones de música clásica",
      "Constructoras especializadas en arquitectura de salas culturales",
      "Patronatos y fundaciones de arte y cultura de grandes empresas",
      "Marcas de lujo con patrocinio cultural como estrategia de marca"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Orquestas filarmónicas y fundaciones de música clásica",
    "msdSpecs": {
      "paletteNote": "Classical Music, Cultural Venues, Premium Arts",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Concert hall sections, sound waves, wood",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5F5F0",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#3C1414",
      "mutedText": "#52525B",
      "accent": "#8B0000",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "106",
    "code": "EST-106",
    "name": "QUANTUM CHROMODYNAMICS COLOR FIELD",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€3,997   |  Precio Sistema Bundle: €11,997 · Bundle €11,997",
    "minPriceEur": 3997,
    "prompt": "Visualización de campos cuánticos de color como sistema de diseño de máxima complejidad técnica y belleza matemática: CAMPO DE GLUONES: El fondo de cada página es una visualización del campo de gluones — líneas de campo que conectan 'quarks' (nodos de datos) con intensidad proporcional a la fuerza de la relación entre datos. Las líneas de campo siguen ecuaciones de Yang-Mills numéricamente calculadas y representadas vectorialmente. CARGAS DE COLOR QCD: La teoría QCD usa tres 'colores' (rojo, verde, azul) que se combinan siempre en 'blanco'. Sistema de clasificación de datos: → Rojo QCD (#FF1744): datos de riesgo/problema/amenaza → Verde QCD (#00C853): datos de oportunidad/solución/crecimiento → Azul QCD (#2979FF): datos de proceso/neutros/estructura → Blanco QCD (#FFFFFF): síntesis final donde los tres convergen HADRONIZACIÓN: El proceso donde quarks se combinan en hadrones visibles — visualizado como la convergencia de datos en conclusiones: Tres líneas de datos (rojo+verde+azul) convergen en un punto de conclusión blanco brillante. La física como narrativa.\" PRECIO MÁXIMO DEL CATÁLOGO: €3,997 individual / €11,997 bundle LICENCIAS: Máximo 5 licencias vendidas en existencia simultánea",
    "niches": [
      "Consultoría Estratégica",
      "Marcas Premium",
      "Educación Superior"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Consultoría Estratégica",
    "msdSpecs": {
      "paletteNote": "Quark Colors/QCD",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Quantum chromodynamics, gluon fields, color",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#FF1744",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF174433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "neon"
    }
  },
  {
    "id": "107",
    "code": "EST-107",
    "name": "ZERO-GRAVITY SPACE STATION DESIGN",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Interfaces de estación espacial en gravedad cero como documento: PRINCIPIOS DE DISEÑO EN CERO-G: → NO HAY ARRIBA NI ABAJO: Cada elemento del documento funciona rotado a 0°, 90°, 180° o 270° — el diseño es isotrópico → REDUNDANCIA CRÍTICA: Información importante aparece 3 veces en diferentes formatos (texto, visual, numérico) → ALERT HIERARCHY: 5 niveles de alerta con colores NASA exactos: Verde (#00C853), Azul (#2979FF), Amarillo (#FFD600), Naranja (#FF6D00), Rojo (#D50000) → MODULAR CONFIGURATION: Cada panel de datos es independiente y puede 'flotar' a cualquier posición MATERIALES DE ESTACIÓN ESPACIAL: → Aluminio anodizado negro: #0A0A12 (estructuras principales) → Panel de control gris: #1C2128 (superficies de datos) → Ventana hacia el espacio: Fondo de estrella en pastillas de datos → Handrails (pasamanos): Líneas amarillas #FFD600 de navegación → Velcro visual: Texturas de anclaje en puntos de datos críticos INSTRUMENTACIÓN ESPACIAL: → Indicadores de vida útil (countdown timers) para deadlines → Gauges circulares para KPIs (como manómetros de presión) → Sistema de comunicación: mensajes en formato de transmisión NASA → Telemetría: stream de datos en tiempo real simulado → Coordenadas orbitales: localización del proyecto en el 'espacio' estratégico visualizado como coordenadas de órbita",
    "niches": [
      "Agencias espaciales (ESA, NASA) en comunicación corporativa",
      "Empresas de New Space (SpaceX, Blue Origin, Rocket Lab)",
      "Defensa y aeronáutica de alta complejidad",
      "Startups de tecnología espacial y satélites"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Agencias espaciales (ESA, NASA) en comunicación corporativa",
    "msdSpecs": {
      "paletteNote": "Space Tech, Aviation Premium, Futuristic Hospitality",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Superficie brutal · Radio 4px · Borde 3px",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0A12",
      "surface": "#0A0A12",
      "card": "#1C2128",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#2979FF",
      "accentSecondary": "#34D399",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #2979FF",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "108",
    "code": "EST-108",
    "name": "LIVING DOCUMENT BIOFILM",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,497 · Bundle €8,497",
    "minPriceEur": 2997,
    "prompt": "Biología de los microorganismos como sistema de diseño de datos: MICROSCOPY AESTHETIC: Cada página como una imagen de microscopio de alta resolución — los datos son organismos que viven en ese espacio: → Fondo: Agar de cultivo (#F8F5E8) o preparación oscura (#0A1208) → Colonias: clusters de datos relacionados que crecen juntos → Mycelium networks: conexiones entre datos como redes miceliales → Cell walls: bordes de contenedores como membranas celulares → Flagella: extensiones de datos hacia información relacionada COLORES DE TINCIÓN HISTOLÓGICA: La ciencia usa tinciones específicas para diferentes estructuras: → Hematoxilina (#3D0B6B — violeta): Núcleos (datos centrales) → Eosina (#FF6B9D — rosa): Citoplasma (datos de soporte) → PAS (#FF4444 — rojo): Polisacáridos (datos de relaciones) → Azul de metileno (#0044CC): Bacterias (datos competidores) ORGANISMOS DE DATOS: → CELL DIVISION: Un dato que genera otros datos se muestra como mitosis — célula dividiéndose en dos → QUORUM SENSING: Cuando los datos alcanzan una masa crítica el diseño 'enciende' una señal visual de activación → APOPTOSIS: Datos que se eliminan del sistema se muestran como células en apoptosis (fragmentación controlada)",
    "niches": [
      "Empresas de biotech, synthetic biology y bioinformática",
      "Instituciones de investigación médica de vanguardia",
      "Fondos de inversión en life sciences y healthcare tech",
      "Agencias de innovación en sectores altamente disruptivos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de biotech, synthetic biology y bioinformática",
    "msdSpecs": {
      "paletteNote": "Agar/Micro-Green",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Biofilm textures, petri dish circles, colony",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#FF6B9D",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF6B9D33",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "109",
    "code": "EST-109",
    "name": "MASTER CHESS ENDGAME NOTATION",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐 EXTREMA",
    "difficulty": "██████ MUY ALTA",
    "ticketRange": "€1,997   |  Precio Sistema Bundle: €5,997 · Bundle €5,997",
    "minPriceEur": 1997,
    "prompt": "El ajedrez como sistema de pensamiento y su representación visual como lenguaje de diseño estratégico: TABLERO COMO GRID: La cuadrícula de 8×8 del tablero de ajedrez como sistema de diseño de página — perfectamente modular y matemáticamente definido. Colores alternativos en dos valores muy próximos (no blanco/negro extremo): #F0D9B5 (casilla clara) y #B58863 (casilla oscura). PIEZAS COMO ELEMENTOS DE INFORMACIÓN: Las piezas del ajedrez como iconografía del documento: → ♔ Rey: El elemento más importante / la decisión crítica → ♕ Reina: El recurso más poderoso / la estrategia maestra → ♖ Torre: Las fortalezas del sistema / los pilares → ♗ Alfil: Los expertos especializados / las ventajas diagonales → ♘ Caballo: Las soluciones no lineales / los saltos creativos → ♙ Peón: Los recursos base / las tácticas de ejecución NOTACIÓN COMO NARRATIVA: → Movimientos en notación algebraica como hitos del proyecto → Análisis de variantes (!) (??) como evaluación de opciones → Diagramas de posición como snapshots de estado del proyecto → Evaluación (+/-) como sistema de scoring de KPIs",
    "niches": [
      "Consultoras de estrategia competitiva y war gaming",
      "Academias y plataformas de ajedrez online (Chess.com nivel)",
      "Think tanks geopolíticos y de inteligencia estratégica",
      "CEOs que usan el ajedrez como metáfora de su filosofía"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Consultoras de estrategia competitiva y war gaming",
    "msdSpecs": {
      "paletteNote": "Strategic Gaming, Chess Education, Decision Science",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Algebraic notation, piece silhouettes, move",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F0D9B5",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#B58863",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "110",
    "code": "EST-110",
    "name": "FRACTAL INVESTMENT HORIZON",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "Fractales financieros y matemáticos como sistema de diseño: FRACTALES IMPLEMENTADOS: → MANDELBROT SET: El conjunto de Mandelbrot en escala de zooms sucesivos como fondos de sección — cada zoom revela nueva complejidad, como el análisis financiero en distintas escalas → JULIA SETS: Variantes del conjunto de Julia como identidad visual de cada categoría de activo (acciones, bonos, alternativos) → SIERPINSKI TRIANGLE: Triángulo de Sierpinski como visualización de la asignación de activos a múltiples niveles → BARNSLEY FERN: El helecho de Barnsley como crecimiento compuesto — reinversión de dividendos visualizada → DRAGON CURVE: Curva del dragón como complejidad de productos estructurados y derivados ESCALA DE TIEMPO FRACTAL: El mismo fractal renderizado en diferentes escalas de zoom representa diferentes horizontes temporales de inversión: → Zoom 1x: Horizonte 30 años (estrategia generacional) → Zoom 4x: Horizonte 10 años (ciclo de inversión) → Zoom 16x: Horizonte 3 años (ciclo operativo) → Zoom 64x: Horizonte 1 año (ejecución táctica)",
    "niches": [
      "Family offices multigeneracionales (AUM > €500M)",
      "Gestoras de fondos de inversión alternativos (PE, Hedge)",
      "Equipos de treasury de corporaciones multinacionales",
      "Bancos privados suizos en comunicación con clientes UHNWI"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Family offices multigeneracionales (AUM > €500M)",
    "msdSpecs": {
      "paletteNote": "Black/Gold/Fractal",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Mandelbrot zooms, market fractals, iteration",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#8B0000",
      "mutedText": "#52525B",
      "accent": "#1B4F8A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "111",
    "code": "EST-111",
    "name": "MEMENTO MORI CORPORATE VANITAS",
    "collection": "UHT Entrega 1 (087-111)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "███████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La pintura vanitas flamenca del siglo XVII (Harmen Steenwijck, Pieter Claesz, Jan Davidsz. de Heem) reinterpretada para el documento ejecutivo de máxima reflexión estratégica: ICONOGRAFÍA VANITAS CORPORATIVA: Los símbolos tradicionales del vanitas actualizados: → CALAVERA (traditional): → LOGO DE EMPRESA EXTINTA Las empresas que no existirán en 10 años, dibujadas como memento mori para el cliente → RELOJ DE ARENA (traditional): → COUNTDOWN TIMER El tiempo finito de la ventana de oportunidad → VELA ENCENDIDA (traditional): → RUNWAY DE STARTUP La cera que se consume = el capital disponible → LIBRO ABIERTO (traditional): → EL DOCUMENTO PRESENTE El conocimiento como único bien imperecedero → FLORES MARCHITAS (traditional): → PRODUCTOS OBSOLETOS Lo que fue pujante y ya no lo es → MONEDAS Y JOYAS: → MÉTRICAS FINANCIERAS La riqueza terrenal en su contexto de impermanencia TRATAMIENTO PICTÓRICO: Fotografías de bodegones contemporáneos de objetos corporativos (teléfonos, laptops, contratos, tarjetas de visita) tratadas con tonalidades y técnica de iluminación del vanitas holandés: → Fondo oscuro (#0A0805) casi negro → Luz lateral focalizada (chiaroscuro caravaggiesco) → Colores ricos y saturados en los objetos (#8B0000, #C9A84C) → Textura de barniz y craquelado sobre las imágenes TIPOGRAFÍA VANITAS: → Textos en latín integrados: 'Tempus fugit', 'Ars longa', 'Sic transit gloria mundi' como elementos de diseño → Serif antigua en sepia sobre fondos oscuros → Versalitas pequeñas con mucho tracking para inscripciones",
    "niches": [
      "El buyer más sofisticado del catálogo completo",
      "CEOs/Fundadores de 50+ años reflexionando sobre legado",
      "Family offices en planificación de transferencia generacional",
      "Despachos de sucesión empresarial y planificación patrimonial"
    ],
    "idealProducts": [
      "MÉTRICAS FINANCIERAS                           \r\n    La riqueza terrenal en su contexto de impermanencia               \r\n                                                                          \r\n  TRATAMIENTO PICTÓRICO:                                                  \r\n  Fotografías de bodegones contemporáneos de objetos corporativos       \r\n  (teléfonos, laptops, contratos, tarjetas de visita) tratadas          \r\n  con tonalidades y técnica de iluminación del vanitas holandés:",
      "Fondo oscuro (#0A0805) casi negro",
      "Luz lateral focalizada (chiaroscuro caravaggiesco)",
      "Colores ricos y saturados en los objetos (#8B0000, #C9A84C)",
      "Textura de barniz y craquelado sobre las imágenes                  \r\n                                                                          \r\n  TIPOGRAFÍA VANITAS:"
    ],
    "buyerProfile": "El buyer más sofisticado del catálogo completo",
    "msdSpecs": {
      "paletteNote": "Legacy Planning, Heritage Consulting, Philosophical Leadership",
      "typographyNote": "Outfit (Display) + Plus Jakarta Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "╚═══════╩═══════════════════════════════════════════════════════════════════════╝\r\n```\r\n\r\n---\r\n\r\n## 📈 MÉTRICAS DE ASIGNACIÓN — PARTE B\r\n\r\n```\r\n╔════════════════════════════════════════════════════════════════════════════╗ Vanitas still life, hourglass, extinguished",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0805",
      "surface": "#0A0805",
      "card": "#8B0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#C9A84C",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "glass"
    }
  },
  {
    "id": "112",
    "code": "EST-112",
    "name": "SUMERIAN CLAY TABLET DECODED",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La escritura cuneiforme sumeria y su soporte en arcilla cocida como sistema de diseño para documentos de máxima antigüedad y autoridad temporal. El primer sistema de gestión del mundo como plantilla para la gestión contemporánea. SISTEMA VISUAL DE TABLILLA: SOPORTE FÍSICO SIMULADO: Cada página reproduce la superficie de una tablilla de arcilla en alta resolución fotográfica — no ilustrada, sino escaneada de tablillas reales procesadas digitalmente: → Textura base: Arcilla cocida color siena claro (#C4956A) → Superficie: Micro-irregularidades de arcilla (noise orgánico) → Bordes: Bisel suave que simula el grosor de la tablilla → Aging: Grietas finas en patrón de tensión de cocción → Desgaste: Zonas de abrasión en esquinas y zonas de contacto ESCRITURA CUNEIFORME COMO SISTEMA VISUAL: Los signos cuneiformes sumerios como iconografía del documento: → 𒀭 (AN/DINGIR) — Dios/Autoridad → Logo o emblema del cliente → 𒂗 (EN) — Señor/Líder → CEO o decisor principal → 𒄑 (GIŠ) — Madera/Recurso → Activos de la empresa → 𒀭𒂗𒍪 — Sequencia de autoridad como firma digital Los cuneiformes se usan como elementos decorativos de sección y como sistema de iconografía secundaria junto a texto moderno. SISTEMA BILINGÜE CUNEIFORME/MODERNO: Cada sección tiene un encabezado dual: → Línea superior: Cuneiforme transliterado del concepto → Línea inferior: El concepto en idioma moderno → Entre ambas: Línea de separación de 0.5px en tinta oscura COLUMNAS DE REGISTRO CONTABLE: Las tablillas de contabilidad sumeria usaban columnas verticales separadas por incisiones — reproducidas como el sistema de grid del documento. Las incisiones son líneas de 1px en #7A5C3A. SELLOS CILÍNDRICOS (Cylinder Seals): Los sellos cilíndricos mesopotámicos — cuando se hacían rodar sobre arcilla húmeda producían frisos continuos de imágenes — recreados como bordes de página: bandas horizontales de motivos geométricos y figuras en repetición continua, como papel pintado antiguo. SISTEMA DE NUMERACIÓN SEXAGESIMAL: Los sumerios usaban base 60 (de ahí nuestros 60 minutos y 360°). Los datos numéricos del documento se presentan en numeración sexagesimal como dato paralelo al sistema decimal moderno, añadiendo una capa de profundidad histórica.",
    "niches": [
      "Museos de historia antigua y arqueología (Louvre, British Museum)",
      "Universidades con departamentos de estudios del Cercano Oriente",
      "Empresas de contabilidad y auditoría con herencia centenaria",
      "Bancos de inversión que quieren comunicar longevidad y tradición"
    ],
    "idealProducts": [
      "Informes anuales de instituciones centenarias",
      "Whitepapers de historia económica y financiera",
      "Metodologías propietarias de gestión con narrative histórico",
      "Propuestas para proyectos de patrimonio cultural"
    ],
    "buyerProfile": "Museos de historia antigua y arqueología (Louvre, British Museum)",
    "msdSpecs": {
      "paletteNote": "Archaeology, Ancient History Museums, Sumerian Studies",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Clay texture, cuneiform unicode, tablet grid,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#3D2314",
      "mutedText": "#52525B",
      "accent": "#1B4F8A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "113",
    "code": "EST-113",
    "name": "EGYPTIAN PAPYRUS CODEX IMPERIAL",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,497 · Bundle €8,497",
    "minPriceEur": 2997,
    "prompt": "El codex imperial egipcio como sistema documental de autoridad faraónica aplicado al documento ejecutivo contemporáneo. SOPORTE PAPIRO HIPERREALISTA: → Fibras horizontales de papiro en alta resolución (#D4B896) → Fibras verticales cruzadas ligeramente más oscuras (#C4A882) → Envejecimiento diferencial: más oscuro en bordes, más claro en centro (envejecimiento natural del papiro) → Roturas del borde: perfil irregular del papiro real → Manchas de humedad milenaria en zonas estratégicas SISTEMA JEROGLÍFICO COMO DISEÑO: Los jeroglíficos egipcios son simultáneamente fonéticos, ideográficos y pictóricos — la escritura más visualmente rica de la historia. Sistema de uso en el documento: → CARTUCHOS REALES: Óvalos con nombre del cliente en jeroglífico (cada cliente recibe su nombre transliterado en jeroglífico personalizado como elemento de identidad) → COLUMNAS DE JEROGLÍFICOS: Texto decorativo en columnas verticales de jeroglíficos en márgenes, como en los templos → VIÑETAS NARRATIVAS: Escenas estilo Libro de los Muertos que narran el 'viaje' del proyecto del cliente → REGISTRO DE OFRENDA: Tabla de ofrendas egipcia como framework de presentación de servicios y propuestas CÁNON DE PROPORCIONES EGIPCIO: Las figuras humanas egipcias seguían un grid de 18 cuadrados (canon de proporción). Este grid estructura el layout del documento: → Cabeza: 2 cuadrados = título de sección → Torso: 6 cuadrados = contenido principal → Piernas: 6 cuadrados = datos de soporte → Pies: 4 cuadrados = referencias y pie de página PERSPECTIVA EGIPCIA (TORSIÓN): Los egipcios dibujaban figuras con cabeza y piernas de perfil pero torso de frente — 'perspectiva cognitiva' sobre 'real'. En el documento: el dato más importante se muestra siempre 'de frente' (máximo tamaño), independientemente de su posición narrativa. La importancia determina el tamaño, no la perspectiva.",
    "niches": [
      "Museos egipcios y colecciones de antigüedades",
      "Institutos de arqueología y estudios del Antiguo Egipto",
      "Marcas de lujo con narrativa de eternidad y permanencia",
      "Empresas de turismo premium en Egipto y el Mediterráneo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Museos egipcios y colecciones de antigüedades",
    "msdSpecs": {
      "paletteNote": "Papyrus/Fade Ink",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fibrous texture, hieroglyphics, papyrus rolls,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#3D2314",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#CC2200",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "114",
    "code": "EST-114",
    "name": "BYZANTINE MOSAIC CODEX",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "El mosaico tardoantiguo y bizantino como sistema de composición visual para documentos de máxima solemnidad y permanencia. SISTEMA DE TESELAS DIGITALES: Cada elemento visual del documento se construye como mosaico — no como superficie continua sino como acumulación de teselas individuales de 2×2px a 8×8px según la zona: → Fondo de oro: Teselas de 3×3px en 5 tonos de dorado (#D4AF37, #C9A84C, #B8960C, #E8C84A, #F0D060) en patrón pseudo-aleatorio que simula la irregularidad del mosaico real → Figuras: Teselas de 2×2px en colores de alta saturación → Bordes de figura (andamento): Líneas de teselas que siguen el contorno de cada forma, creando el efecto halo del mosaico FONDO DE ORO (FOND D'OR): El fondo dorado no es un color — es una superficie que emite luz: → Base: #C9A84C con variaciones ±15% en L (lightness HSL) → Micro-reflexiones: Cada 7-12 teselas, una tesela en #F5E199 (oro claro) simulando teselas inclinadas que capturan más luz → Profundidad: Gradiente radial muy sutil oscureciendo bordes → Brillo: Overlay radial #FFFFFF opacity 0.05 en zona central ICONOSTASIS COMO LAYOUT: La estructura del iconostasis ortodoxo como sistema de page layout: → DEESIS ROW (fila central): El argumento principal del documento → APOSTLE ROW (segunda fila): Los pilares de soporte del argumento → PROPHET ROW (tercera fila): Las fuentes y referencias → LOCAL ROW (fila local): Elementos específicos del cliente CLOISONNÉ DIGITAL (Tabiques de separación): Las líneas doradas que separan zonas de color en el esmalte cloisonné recreadas como sistema de separación de contenidos: → Borders: 2px solid #D4AF37 entre todos los módulos de datos → Esquinas: Pequeñas flores de lis o cruces en las intersecciones TIPOGRAFÍA UNCIAL TARDOANTIGUA: → Display: Uncial mayúscula dorada sobre azul imperial → Cuerpo: Minúscula carolingia en color crema sobre dorado → Uso de IC XC NIKA (monograma cristológico) como elemento decorativo adaptado al contexto corporativo del cliente",
    "niches": [
      "Iglesias ortodoxas y católicas en comunicación institucional",
      "Museos de arte tardoantiguo y medieval (Louvre, Met, Hermitage)",
      "Fundaciones culturales con herencia mediterránea y cristiana",
      "Marcas de lujo italianas y griegas con narrativa imperial"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Iglesias ortodoxas y católicas en comunicación institucional",
    "msdSpecs": {
      "paletteNote": "Orthodox Church, Byzantine Art Museums, Mosaic Conservation",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Byzantine tesserae pattern, halo backgrounds,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#8B0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#2D5A27",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "115",
    "code": "EST-115",
    "name": "PERSIAN MINIATURE ILLUMINATED",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "La miniatura persa clásica de los manuscritos Shahnama y Khamsa como sistema de diseño documental de máxima densidad visual: PRINCIPIOS DE COMPOSICIÓN DE LA MINIATURA PERSA: PERSPECTIVA ELEVADA (Raised Horizon): Las miniaturas persas no usan perspectiva occidental — el horizonte está siempre elevado mostrando el suelo en su máxima extensión. En el documento: los datos se despliegan como un campo de visión total — ningún dato queda 'detrás' de otro, todos son igualmente visibles en el espacio de la página. HORROR VACUI SELECCIONADO: La miniatura persa llena CADA centímetro con detalle — flores, nubes, rocas, texto — sin dejar nunca espacio vacío. En el documento: las zonas de máxima densidad de datos tienen fondos de arabescos vegetales de extrema finura (líneas de 0.25px).",
    "niches": [
      "Museos de arte islámico (Aga Khan Museum, Museum of Islamic Art)",
      "Empresas del Golfo Pérsico con comunicación de máximo lujo",
      "Casas de subasta para colecciones de arte islámico",
      "Embajadas de Irán, Turquía y países árabes en comunicación top"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Museos de arte islámico (Aga Khan Museum, Museum of Islamic Art)",
    "msdSpecs": {
      "paletteNote": "Mineral Pigments",
      "typographyNote": "Manrope (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Persian miniature borders, high detail flora,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#003087",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#CC2200",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "116",
    "code": "EST-116",
    "name": "MAYAN CODEX ASTRONOMICAL",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "Los códices mayas del período clásico tardío como sistema visual de documentos de previsión y planificación a largo plazo. SOPORTE AMATE: El códice maya estaba escrito sobre corteza de árbol amate tratada con cal — superficie de color ocre cremoso (#E8D5A3) con textura de fibra vegetal y vetas naturales de la corteza. Los pliegues del biombo (screenfold) son visibles como líneas de 2px en #A08858 dividiendo las 'páginas' del códice. GLIFOS MAYAS COMO ICONOGRAFÍA: El sistema glífico maya — el más complejo de América — como sistema de iconografía de sección: → Glifo AJAW (señor/líder): Para el CEO o la autoridad máxima → Glifo KIN (sol/día): Para fechas y hitos temporales → Glifo HAAB (año): Para ciclos anuales y planificación → Glifo TZOTZIL: Para ciclos rituales = ciclos de negocio → Glifos de los 20 nawales: Como 20 categorías de análisis CALENDARIO DE RUEDA COMO VISUALIZACIÓN: La Rueda Calendárica maya (52 años) como visualización de roadmap: → Rueda exterior (Haab, 365 días): Timeline del proyecto → Rueda interior (Tzolkin, 260 días): Ciclos operativos → Intersección de ruedas: Los momentos de máxima oportunidad → Centro de la rueda: El objetivo último del proyecto SISTEMA NUMÉRICO DE PUNTOS Y BARRAS: Los mayas usaban puntos (1) y barras (5) en base vigesimal (20). Los datos numéricos se presentan en sistema maya paralelo al decimal, como capa histórica de autoridad matemática.",
    "niches": [
      "Empresas de planificación estratégica a largo plazo",
      "Instituciones académicas de estudio mesoamericano",
      "Marcas mexicanas y guatemaltecas de lujo con orgullo cultural",
      "Organizaciones de sostenibilidad con perspectiva multigeneracional"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de planificación estratégica a largo plazo",
    "msdSpecs": {
      "paletteNote": "Mesoamerican Studies, Mayan Archaeology, Latin American Heritage",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Folded screenfold, Mayan glyphs, venus cycle,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC2200",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#CC2200",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "117",
    "code": "EST-117",
    "name": "INDUS VALLEY SCRIPT DECODED",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "El misterio del Valle del Indo — la escritura que no podemos leer pero cuya estructura matemática revela una mente extraordinaria — como sistema de diseño para documentos que comunican complejidad y profundidad más allá de lo inmediatamente comprensible. LOS SELLOS DEL INDO (Indus Seals): Los 4,000+ sellos de piedra grabada son los objetos más fascinantes de esta civilización. Cada uno contiene: → Un animal grabado (unicornio, elefante, rinoceronte, toro) → Línea de texto en escritura Indo en la parte superior → A veces una figura humana en postura de yoga Estos sellos como elementos de página: cada sección tiene su 'sello' personalizado con el animal emblema del concepto y la 'escritura Indo' (usada decorativamente) sobre él. URBANISMO DE MOHENJO-DARO COMO GRID: La ciudad perfectamente planificada del Indo como sistema de layout: → Calle principal (larga, norte-sur): El argumento central → Calles secundarias perpendiculares: Los argumentos de soporte → Manzanas de casas: Los bloques de datos y análisis → Gran Baño Público: El espacio de conclusión compartida → Graneros: La sección de recursos y bibliografía TERRACOTA DEL INDO: Los objetos de terracota son los únicos testimonios del arte indo — sus texturas y colores como paleta base: → Terracota roja oxidada (#B5471B): Superficie principal → Engobe crema (#E8D5B4): Decoración sobre terracota → Negro de tinta (#2A1A0A): Motivos geométricos pintados → Verde pátina (#4A7A4A): Objetos de cobre envejecido → Blanco calcáreo (#F5F0E8): Cal de las ciudades EL MISTERIO COMO ELEMENTO VISUAL: Lo que no se puede decir con palabras se dice con forma. Las páginas de mayor densidad estratégica tienen elementos de 'escritura Indo' (los signos reales de la escritura no descifrada) distribuidos como pattern de fondo — datos en un idioma que nadie más puede leer, metáfora del conocimiento propietario del cliente.",
    "niches": [
      "Empresas de tecnología con origen en el subcontinente indio",
      "Instituciones académicas de arqueología e historia del Sur de Asia",
      "Consultoras de innovación con filosofía de complejidad sistémica",
      "Marcas de lujo indias que quieren diferenciación histórica"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de tecnología con origen en el subcontinente indio",
    "msdSpecs": {
      "paletteNote": "Terracotta/Unknown",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Indus seal stamps, undeciphered script,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#2A1A0A",
      "surface": "#2A1A0A",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#B5471B",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "118",
    "code": "EST-118",
    "name": "NORDIC RUNIC SAGA SYSTEM",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "Las piedras rúnicas escandinavas, las sagas islandesas y la arquitectura de los grandes salones vikingos (medhus) como sistema de diseño para documentos de fortaleza ejecutiva. MADERA DE ROBLE ENVEJECIDA: Las piedras rúnicas y los objetos de madera de roble de las tradiciones nórdicas como material base: → Madera de roble oscurecida (#3C2010): Superficie principal → Fibra de madera veteada (pattern horizontal): Textura de fondo → Talla directa: Runas 'talladas' en la madera (incrustación visual con sombra interna simulando el relieve del tallado) → Hierro forjado (#4A4A4A): Para bordes y elementos de anclaje → Cuero curtido (#8B5E3C): Para secciones de transición SISTEMA RÚNICO APLICADO: El Futhark Elder (24 runas) como sistema de iconografía de sección: → ᚠ FEHU (ganado/riqueza): Sección financiera → ᚢ URUZ (poder/vitalidad): Sección de fortalezas → ᚦ THURISAZ (espina/defensa): Sección de riesgos → ᚨ ANSUZ (mensaje/comunicación): Sección de comunicación → ᚱ RAIDHO (viaje/proceso): Sección de roadmap → ᚲ KENAZ (luz/conocimiento): Sección de insights → ᚷ GEBO (regalo/asociación): Sección de partnerships → ᚹ WUNJO (alegría/éxito): Sección de resultados → ... (runas como índice visual de todo el documento) ENTRELAZADOS NÓRDICOS (Knotwork): Los entrelazados celto-nórdicos infinitos como elementos decorativos: → Bordes de página en knotwork SVG de alta complejidad → Iniciales de sección en estilo Oseberg art style → Serpiente Jörmungandr como separador circular entre secciones → Yggdrasil (árbol del mundo) como estructura del índice visual",
    "niches": [
      "Empresas escandinavas premium (Noruega, Suecia, Dinamarca)",
      "Industrias de defensa y seguridad con herencia nórdica",
      "Marcas de outdoor, expedición y aventura de élite",
      "Consultoras de liderazgo con filosofía de fortaleza y resistencia"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas escandinavas premium (Noruega, Suecia, Dinamarca)",
    "msdSpecs": {
      "paletteNote": "Nordic Heritage, Viking Museums, Scandinavian Luxury",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Wood grain texture, Norse runes, knotwork",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#8B0000",
      "mutedText": "#52525B",
      "accent": "#3C2010",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "119",
    "code": "EST-119",
    "name": "SYNCHROTRON RADIATION MAPPING",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Las visualizaciones de radiación de sincrotrón como sistema de representación de datos de máxima precisión y autoridad científica: PATRONES DE DIFRACCIÓN: Los patrones de difracción de rayos X en cristales (como los famosos de Rosalind Franklin que revelaron el ADN) como sistema de fondo de datos: → Anillos concéntricos de difracción en gradiente de intensidad → Puntos de reflexión (spots) distribuidos según simetría cristalina → El patrón de difracción ES el fingerprint único del material — en el documento: el fingerprint único de la empresa ESPECTROS DE ABSORCIÓN XANES/EXAFS: Las curvas de absorción de rayos X cerca del borde (XANES) y su estructura extendida (EXAFS) como visualización de KPIs: → Eje X: Variable temporal o categórica de los datos → Eje Y: La magnitud del KPI medido → Las oscilaciones de EXAFS: Variaciones sobre el baseline → El borde de absorción: El umbral crítico de decisión MAPA DE FLUORESCENCIA (X-ray Fluorescence Mapping): Los mapas de distribución elemental por XRF — donde cada punto del mapa muestra la concentración de un elemento químico en una muestra — como visualización de mapas de calor de datos: → Gradiente espectral: negro→azul→verde→amarillo→rojo según la concentración del dato en cada zona del mapa → Resolución: 512×512 o 1024×1024 pixels de datos → Escala de barra de color con valores exactos de concentración",
    "niches": [
      "Laboratorios de sincrotrón (ESRF, Diamond, ALBA, DESY)",
      "Empresas de ciencia de materiales y nanotecnología",
      "Farmacéuticas con investigación de estructura cristalina",
      "Institutos de arqueometría y análisis de patrimonio cultural"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Laboratorios de sincrotrón (ESRF, Diamond, ALBA, DESY)",
    "msdSpecs": {
      "paletteNote": "Blackbody/Hot Plasma",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tokamak torus layout, magnetic field lines,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000010",
      "surface": "#000010",
      "card": "#0000FF",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#00FF00",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "120",
    "code": "EST-120",
    "name": "GENOME SEQUENCING ARCHITECTURE",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La bioinformática genómica — las herramientas de visualización de secuencias, variantes genéticas y expresión génica — como sistema de representación de datos empresariales de alta densidad: SEQUENCE ALIGNMENT VISUALIZATION: Las alineaciones de secuencias múltiples (MSA) como tabla de datos: → Columnas: Las posiciones de la secuencia (variables temporales) → Filas: Las entidades comparadas (competidores, productos) → Colores por base: A=#FF4444(rojo), T=#4444FF(azul), G=#44BB44(verde), C=#FF8800(naranja) → Consenso: Barra inferior mostrando el dato más frecuente → Conservación: Height plot de identidad a lo largo del tiempo GENOME BROWSER LAYOUT: La interfaz de UCSC Genome Browser o IGV como sistema de visualización de múltiples layers de datos simultáneos: → Escala cromosómica superior: El timeline general del proyecto → Tracks de datos: Cada indicador como un 'track' de expresión → Zoom anidado: De vista general a detalle específico → Anotaciones: Genes = Proyectos, Exones = Hitos clave VARIANT CALLING VISUALIZATION: Las variantes genéticas (SNPs, indels) como alertas de cambio: → Variante benigna (rs comun): Cambio esperado, planificado → Variante de significado incierto (VUS): Dato ambiguo → Variante patogénica: Riesgo crítico que requiere acción",
    "niches": [
      "Empresas de genomics, biotech y diagnóstico molecular",
      "Hospitales y centros médicos de genómica clínica",
      "Startups de medicina de precisión y farmacogenómica",
      "Fondos de inversión especializados en life sciences"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de genomics, biotech y diagnóstico molecular",
    "msdSpecs": {
      "paletteNote": "Genomics, Biotech Research, Molecular Biology",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "DNA helix motifs, sequence alignment grid,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#050608",
      "surface": "#0C0F14",
      "card": "#121721",
      "text": "#F0FDF4",
      "mutedText": "#86EFAC",
      "accent": "#FF4444",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF444433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "121",
    "code": "EST-121",
    "name": "DARK MATTER COSMOLOGICAL MAP",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los mapas de distribución de materia oscura del universo observable — obtenidos por weak gravitational lensing del Planck satellite y el Dark Energy Survey — como sistema visual para documentos que trabajan con lo que no se ve pero que todo lo determina. COSMIC WEB COMO ESTRUCTURA: La red cósmica (cosmic web) — filamentos de materia oscura que conectan supercúmulos de galaxias y rodean vacíos cósmicos — como el sistema de conexiones entre datos: → Filamentos: Conexiones de alta densidad entre datos relacionados → Nodos (galaxy clusters): Los datos de mayor importancia/masa → Vacíos cósmicos: Los espacios en blanco = silencio de significado → Hoja cósmica (cosmic sheet): Estructuras bidimensionales de datos MAPA DE TEMPERATURA CMB: El Cosmic Microwave Background — la imagen más antigua del universo (380,000 años después del Big Bang) — como mapa de calor de datos: → Fluctuaciones de temperatura (ΔT/T = 10⁻⁵) = variaciones de KPI → Paleta de Planck: azul frío → rojo caliente en las fluctuaciones → El promedio uniforme: la baseline de comparación de datos GRAVITATIONAL LENSING EFFECT: El efecto de lente gravitacional — donde la materia oscura dobla la luz de galaxias detrás de ella creando arcos y anillos Einstein — como efecto visual de distorsión en zonas de datos críticos: → Los datos más importantes tienen un 'halo' de distorsión visual → El anillo de Einstein como elemento de frame para conclusiones",
    "niches": [
      "Observatorios astronómicos y programas espaciales (ESA, NASA)",
      "Fondos de venture capital que invierten en lo no visible aún",
      "Consultoras de inteligencia estratégica y foresight",
      "Empresas de IA que trabajan con datos latentes no observables"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Observatorios astronómicos y programas espaciales (ESA, NASA)",
    "msdSpecs": {
      "paletteNote": "Void/Cosmic Web",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Dark matter filaments, CMB texture, lensing",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000005",
      "surface": "#000005",
      "card": "#030A1A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF6600",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "122",
    "code": "EST-122",
    "name": "METAMATERIAL PHOTONIC CRYSTAL",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "Los cristales fotónicos y metamateriales como sistema de diseño de la materia más sofisticada que el ser humano ha creado: STRUCTURAL COLOR SYSTEM: Los colores estructurales — producidos por interferencia de luz en nanopatrones periódicos, no por pigmentos — como sistema cromático: → Al mirar desde 0°: El documento muestra sus colores primarios → Simulado en 2D: Gradientes que varían de frío a cálido en dirección diagonal, imitando el cambio de ángulo de visión → Iridiscencia selectiva: Cada zona del documento tiene un color que 'cambia' según el tamaño de su estructura visual NANOPATRONES COMO TEXTURA: Las estructuras periódicas a nanoescala como macro-patrones: → Opal fotónico: Esferas en empaquetamiento cúbico centrado (pattern de círculos tangentes en disposición hexagonal cerrada) → Lamelar: Capas alternadas de dos materiales (patrón de rayas paralelas ultra-finas en dos colores complementarios) → Cilíndrico: Cilindros paralelos en matriz (patrón de columnas) → Gyroid: Superficie bicontinua de triple periodicidad (el patrón más complejo — presente en las alas de Callophrys rubi) BANDGAP FOTÓNICO COMO JERARQUÍA: El band gap fotónico — el rango de frecuencias de luz que el cristal fotónico no permite propagar — como sistema de jerarquía: → Frecuencias prohibidas (band gap): Los datos confidenciales → Frecuencias permitidas (passing bands): Los datos comunicables → Borde de banda: El umbral de decisión estratégica",
    "niches": [
      "Empresas de materiales avanzados y nanotecnología",
      "Industria de óptica, fotónica y comunicaciones cuánticas",
      "Moda de lujo y joyería usando materiales de vanguardia",
      "Laboratorios de investigación en ciencia de materiales de frontera"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de materiales avanzados y nanotecnología",
    "msdSpecs": {
      "paletteNote": "Photonics, Metamaterials, Optical Engineering",
      "typographyNote": "Manrope (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Photonic crystal refraction, structural color,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "123",
    "code": "EST-123",
    "name": "MYCORRHIZAL NETWORK INTELLIGENCE",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Las redes miceliales y micorrízicas del bosque como sistema de diseño para documentos que trabajan con inteligencia colectiva, ecosistemas empresariales y estructuras sin jerarquía central. SUBSTRATO FORESTAL: El suelo del bosque como soporte documental: → Fondo: Textura de mantillo forestal (#2C1A0E) con: Fragmentos de hojas, fibras de raíz, granos de suelo → Versión clara: Corte transversal de suelo en sección (#C4956A) mostrando capas de humus, raíces y micelio → Versión oscura: Vista nocturna del suelo donde el micelio bioluminiscente ilumina desde dentro SISTEMA DE RED MICELIAL: Las hifas (filamentos de hongo) y sus anastomosis (uniones) como sistema de visualización de redes: → Hifas primarias: Conexiones principales entre nodos de datos (líneas de 1-2px con variación orgánica de grosor) → Hifas secundarias: Conexiones secundarias de soporte (líneas de 0.5px que ramifican desde las primarias) → Anastomosis: Los puntos de fusión = los puntos de síntesis de datos de diferentes fuentes (círculos de unión) → Esporas: Los datos semilla = ideas fundacionales del proyecto → Fructificación: Los resultados visibles sobre el suelo COMUNICACIÓN QUÍMICA (SIGNALING): Los árboles se comunican por señales químicas a través del micelio. En el documento: pulsos de información que viajan por la red: → Gradiente de color a lo largo de las hifas: La información 'fluye' desde el nodo origen al nodo destino → Intensidad de color: La urgencia o importancia del mensaje → Velocidad de la gradiente: La rapidez necesaria de respuesta ÁRBOL HUB (Mother Tree): El árbol más grande y viejo del bosque es el hub central del micelio — conectado con todos los demás. En el documento: El elemento de datos más importante como 'mother node' con el mayor número de conexiones y el mayor diámetro visual.",
    "niches": [
      "Organizaciones de innovación abierta y ecosistemas startup",
      "Consultoras de transformación organizacional no jerárquica",
      "Empresas de economía circular y pensamiento de sistemas",
      "ONGs y movimientos sociales con estructura horizontal"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Organizaciones de innovación abierta y ecosistemas startup",
    "msdSpecs": {
      "paletteNote": "Forest Floor/Mycel.",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Mycelium network graphs, nutrient flow lines,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#C4956A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "124",
    "code": "EST-124",
    "name": "QUANTUM ENTANGLEMENT FIELD",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "El entrelazamiento cuántico y las correlaciones de Bell como sistema de diseño para documentos de análisis de relaciones no evidentes entre factores aparentemente no conectados: ESTADOS CUÁNTICOS SUPERPUESTOS: Antes de la medición, una partícula cuántica existe en superposición de todos sus posibles estados. En el documento: → Los datos antes de ser analizados: representados como superposición de múltiples valores posibles (overlapping gaussians) → El momento de 'medición' (análisis): la superposición colapsa en un valor definido — representado como punto singular → Función de onda: Curva de probabilidad de cada posible outcome PAR ENTRELAZADO COMO SISTEMA DE CORRELACIÓN: Dos partículas entrelazadas — siempre correlacionadas: → Pares de variables de negocio entrelazadas visualizadas como pares de puntos conectados por líneas de correlación cuántica → Color de la línea: El signo de la correlación (#FF4444 = anticorrelación / #44FF44 = correlación directa) → Grosor de la línea: La intensidad de la correlación (Bell value) BELL INEQUALITY VISUALIZATION: Los experimentos de violación de desigualdades de Bell como visualización de correlaciones que superan el límite clásico: → La zona clásica: El rendimiento que cualquier sistema lograría → La zona cuántica: El rendimiento superior posible con estrategias verdaderamente entrelazadas (sinérgicas) → El valor de Tsirelson (2√2): El máximo teórico alcanzable DECOHERENCIA (NOISE CUÁNTICO): La decoherencia — cuando el entorno destruye los estados cuánticos — como visualización del riesgo que destruye las sinergias: → Ruido de decoherencia superpuesto sobre las correlaciones → Tiempo de decoherencia: El horizonte temporal de validez de las correlaciones observadas (vida útil del insight)",
    "niches": [
      "Empresas de computación cuántica (IBM Q, Google Quantum AI)",
      "Laboratorios de investigación en información cuántica",
      "Fondos de inversión en tecnología cuántica y deep tech",
      "Consultoras de sistemas complejos y teoría de redes"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de computación cuántica (IBM Q, Google Quantum AI)",
    "msdSpecs": {
      "paletteNote": "Quantum Physics, Correlation Studies, Entanglement Research",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Bell inequality charts, wave function collapse",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#000008",
      "mutedText": "#52525B",
      "accent": "#FF0055",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF005533",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "neon"
    }
  },
  {
    "id": "125",
    "code": "EST-125",
    "name": "MASTER PERFUMER OLFACTORY MAP",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "La cartografía olfativa de la alta perfumería francesa como sistema de diseño para documentos que existen en el tiempo y tienen diferentes 'notas' de lectura: PIRÁMIDE OLFATIVA COMO ESTRUCTURA: La pirámide del perfume (Top, Heart, Base notes) como arquitectura de página: → NOTAS DE SALIDA (Top notes, 0-30min): La primera impresión — El resumen ejecutivo, la apertura del documento, lo que se lee primero. Ligero, volátil, diseño de alta claridad y impacto. → NOTAS DE CORAZÓN (Heart notes, 30min-3h): El cuerpo real — El análisis profundo, los datos de sustancia. El diseño es más denso y complejo, como las notas florales del corazón. → NOTAS DE FONDO (Base notes, 3h-días): La memoria permanente — Las conclusiones, el legado, lo que permanece. Diseño oscuro, rico, profundo y memorable. RUEDA OLFATIVA DE SEGMENTOS: La rueda de aromas (Fragrance Wheel) de Michael Edwards como sistema de categorización de datos: → Floral: Datos de relaciones y conexiones emocionales → Oriental: Datos de profundidad, historia, complejidad → Madera: Datos estructurales, sólidos y duraderos → Fresco: Datos de tendencias, innovación y futuro FORMAS DE MOLÉCULA AROMÁTICA: Las estructuras moleculares de las moléculas olfativas más famosas como elementos decorativos de alta complejidad: → Muscona (almizcle): Sistema anular de 15 carbonos → Linalool (lavanda): Cadena monoterpénica ramificada → Ionona (violeta): Sistema irónico de doble enlace conjugado → Citral (limón): Aldehído monoterpénico en dos isómeros Estas estructuras como ornamentos de sección — la química del aroma como declaración de sofisticación científica.",
    "niches": [
      "Maisons de perfumería de lujo (Chanel, Dior, Hermès, LV)",
      "Distribuidores y retailers de perfumería nicho y artesanal",
      "Escuelas de perfumería y cosmetología de alto nivel",
      "Consultoras de branding sensorial y marketing experiencial"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Maisons de perfumería de lujo (Chanel, Dior, Hermès, LV)",
    "msdSpecs": {
      "paletteNote": "Scent Gradients",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Olfactory pyramid layout, scent molecule,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#D4AF37",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "126",
    "code": "EST-126",
    "name": "MASTER SOMMELIER TERROIR MAP",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La cartografía de terroir de los grandes viñedos de Borgoña, Burdeos, Champagne y la Toscana como sistema de diseño para documentos de posicionamiento estratégico único e irrepetible: MAPA DE PARCELAS (Vineyard Map): Los mapas de parcelas de los grands crus de Borgoña como layout: → Cada parcela = un área de datos del documento → El código de colores por clasificación: Grand Cru (#D4AF37 oro), Premier Cru (#C0C0C0 plata), Villages (#8B7355 tierra) → Las curvas de nivel topográficas de las colinas como grid de fondo del documento → La exposición solar (sur, este, oeste) de cada parcela como dato de potencial de cada área de negocio RUEDA DE AROMAS DEL VINO (Wine Aroma Wheel): La rueda de aromas de Ann Noble (UC Davis) como sistema de categorización radial de datos: → Nivel 1 (interior): Categorías principales de datos → Nivel 2 (medio): Subcategorías de análisis → Nivel 3 (exterior): Datos específicos y granulares ANÁLISIS SENSORIAL COMO SCORECARDS: Las fichas de cata profesional como sistema de scorecards: → Vista: Claridad y brillantez del dato (transparencia) → Nariz: Primer impacto, la promesa del dato → Boca: La sustancia real, el desarrollo del análisis → Final: La persistencia, el legado del dato → Puntuación: 88-100 puntos Parker como sistema de rating ETIQUETA DE DOMAINE COMO PORTADA: Las etiquetas de los grandes dominios como sistema de portada: → Grabado en seco del escudo o emblema del cliente → Tipografía serif tradicional de etiqueta bordelesa → Cosecha = año de la estrategia documentada → Appellation contrôlée = La validación de calidad del documento",
    "niches": [
      "Châteaux y domaines de vino de lujo en comunicación B2B",
      "Casas de subasta de vinos finos (Christie's Wine, Sotheby's)",
      "Clubs de vino exclusivos y sommeliers con marca personal",
      "Marcas de lujo agroalimentario con herencia de terroir"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Châteaux y domaines de vino de lujo en comunicación B2B",
    "msdSpecs": {
      "paletteNote": "Wine Luxury, Sommelier Education, Terroir Documentation",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Topographic vine rows, AOC map overlays,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#D4AF37",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "127",
    "code": "EST-127",
    "name": "HAUTE HORLOGERIE PERPETUAL CALENDAR",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "El calendario perpetuo de la alta relojería suiza como sistema de visualización temporal de máxima sofisticación mecánica: DISPLAY DE PERPETUAL CALENDAR: La esfera de un reloj de calendario perpetuo tiene típicamente: → Sub-esfera de día de la semana (7 posiciones) → Sub-esfera de fecha (31 posiciones) → Ventana de mes (12 posiciones) → Indicador de año bisiesto (4 posiciones: 1-4) → Indicador de fase lunar (29.5 días por ciclo) Cada uno de estos elementos como sub-visualización de datos en diferentes frecuencias temporales del proyecto. MECANISMO DE CALENDARIO COMO ARQUITECTURA: El mecanismo interno del calendario perpetuo — ruedas de programación mensual, came de año bisiesto, rueda de 48 meses — visible como elemento visual técnico en páginas de arquitectura del sistema: → Vista en explosión del mecanismo: El roadmap técnico del proyecto → Vista ensamblada: El estado actual del sistema → Vista de funcionamiento: El proyecto en operación REGULADOR DE PRECISIÓN: El volante del regulador — la pieza que da el tempo al reloj — como elemento visual del ritmo del proyecto: → Oscilaciones del áncora: Los ciclos de revisión y ajuste → Frecuencia de oscilación (Hz): La velocidad de ejecución → Amplitud del volante: El margen operativo del proyecto MATERIALES DE ALTA RELOJERÍA DIGITALIZADOS: → Platina blastada (#ECECF0): Superficies de trabajo → Tornillos azulados bleuissés (#1A237E): Elementos de anclaje → Rubíes de joyería (#CC0000): Puntos pivote críticos → Oro rojo del puente (#C9784C): Elementos de honor y transición → Acero espejo pulido (#E8E8F0): Superficies de reflexión → Cuerda mainspring (#2A2A2A): La energía almacenada del proyecto",
    "niches": [
      "Manufactures de relojería (Patek, Lange, Breguet, Jaeger)",
      "Grupos de lujo con división de alta relojería (LVMH, Richemont)",
      "Coleccionistas de alta relojería con comunicación personal",
      "Asesores de inversión en relojes como activos alternativos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Manufactures de relojería (Patek, Lange, Breguet, Jaeger)",
    "msdSpecs": {
      "paletteNote": "Grey/Gold/Complica.",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Perpetual calendar module, moon phase,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#1A237E",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "128",
    "code": "EST-128",
    "name": "STOIC MEDITATIONS EXECUTIVE",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,497 · Bundle €8,497",
    "minPriceEur": 2997,
    "prompt": "El pensamiento estoico y su tradición textual — desde la Stoa Poikile de Atenas hasta las Meditaciones de Marco Aurelio — como sistema de diseño para documentos de liderazgo filosófico: ARQUITECTURA DE LA MEDITACIÓN: Las Meditaciones de Marco Aurelio tienen una estructura única: → Sin títulos de sección — la numeración es el único sistema → Párrafos de longitud variable: de una línea a varias páginas → La brevitas como virtud: cada palabra justifica su existencia → Los márgenes amplios para la reflexión del lector En el documento ejecutivo: → Secciones numeradas (I.1, I.2...) sin títulos explicativos → Notas marginales en el estilo de los escoliastas griegos → Sentencias lapidarias en latín/griego como separadores DICOTOMÍA DE CONTROL (Epicteto): El principio estoico fundamental — lo que está en nuestro poder vs lo que no — como sistema visual de clasificación de datos: → ESFERA INTERIOR (φ nuestro control): Fondo sólido blanco, tipografía en negro — claridad absoluta → ESFERA EXTERIOR (fuera de nuestro control): Fondo con noise sutil, tipografía en gris — determinismo → La línea divisoria: El borde entre lo accionable y lo aceptable LOGOS ESTOICO (Razón Universal): El logos — la razón que ordena el universo en la filosofía estoica — como principio organizador del diseño: → Todo tiene un orden subyacente, aunque no sea aparente → La proporción áurea como expresión visual del logos → La geometría sagrada como estructura invisible de cada página",
    "niches": [
      "CEOs y ejecutivos con práctica filosófica estoica explícita",
      "Coaches de liderazgo con posicionamiento de filosofía clásica",
      "Programas de MBA y executive education de máximo nivel",
      "Fundaciones de humanidades y filosofía aplicada al liderazgo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "CEOs y ejecutivos con práctica filosófica estoica explícita",
    "msdSpecs": {
      "paletteNote": "Executive Education, Stoic Philosophy, Leadership Training",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Stoic text layout, Roman numerals, max space,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#4A0E0E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8B6914",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "129",
    "code": "EST-129",
    "name": "ZEN KOAN SYSTEM DESIGN",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La tradición del zen japonés — los monasterios de la escuela Rinzai y Soto, los jardines karesansui, la caligrafía enso — como sistema de diseño para documentos que crean espacio para el pensamiento profundo en lugar de consumo pasivo de información: EL ENSO COMO ELEMENTO CENTRAL: El enso (円相) — el círculo pintado de un solo trazo de pincel en la tradición zen — como elemento visual principal del documento: → El enso abierto (incompleto): El proceso en curso, el proyecto que aún no ha llegado a su plenitud → El enso cerrado (completo): El proyecto realizado, la síntesis → El grosor del trazo: La fuerza y determinación de la ejecución → La caligrafía del enso: Pintado digitalmente con Procreate o Adobe Fresco para mantener la variación orgánica del trazo JARDÍN KARESANSUI COMO LAYOUT: El jardín zen de arena y piedras como sistema de composición: → Arena rastrillada (patrones paralelos): Las líneas de contenido → Piedras estratégicamente colocadas: Los datos clave del documento → El espacio entre piedras: El MA (間) — espacio de significado → El muro del jardín: El borde del documento como límite formal → Liquen sobre piedras: El tiempo y la madurez del insight CALIGRAFÍA ZENGA: La caligrafía de los monjes zen (zenga) — profunda, expresiva, única — como sistema tipográfico: → Títulos: Kanji pintados con pincel virtual en negro sumi → Subtítulos: Transliteración romanji en cursiva ligera → Cuerpo: Tipografía occidental sans-serif ultra-ligera → Koan de apertura: Una pregunta paradójica en el inicio de cada sección que encuadra el contenido que sigue",
    "niches": [
      "Directivos con práctica de meditación y filosofía oriental",
      "Consultoras de management con enfoque de mindfulness",
      "Marcas japonesas premium en comunicación corporativa occidental",
      "Centros de meditación y práctica zen de nivel ejecutivo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Directivos con práctica de meditación y filosofía oriental",
    "msdSpecs": {
      "paletteNote": "Washi/Sumi/Red",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Enso circle frame, koan text placement,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#4A4A4A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4A4A4A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "130",
    "code": "EST-130",
    "name": "SOCRATIC DIALECTIC SYSTEM",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 4,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,497   |  Precio Sistema Bundle: €7,497 · Bundle €7,497",
    "minPriceEur": 2497,
    "prompt": "La tradición del diálogo platónico y la dialéctica hegeliana (tesis-antítesis-síntesis) como estructura visual de documentos de argumentación y análisis de máxima sofisticación: ESTRUCTURA DIALÉCTICA TRIPARTITA: → TESIS: Presentación en columna izquierda — el argumento inicial Tipografía en negro #1A1A1A sobre fondo blanco (#FAFAF8) → ANTÍTESIS: Columna derecha — la refutación o la perspectiva contraria. Tipografía en #4A0E0E sobre fondo crema (#F5EDE0) → SÍNTESIS: Banda inferior de cada módulo — la resolución Tipografía en #1B4F8A sobre fondo neutro (#EEF2F7) Este layout tripartito estructura TODO el documento como un proceso de pensamiento que llega a la síntesis. PAPIRO ATENIENSE: El soporte de los diálogos platónicos — el papiro del siglo V a.C. — como textura base del documento: → Color base: #E8D9B8 (papiro egipcio tratado con aceite de cedro) → Fibras horizontales visibles en textura → Sin márgenes elaborados — el pensamiento no necesita ornato MAYÉUTICA VISUAL: La mayéutica socrática — el arte de 'dar a luz' el conocimiento que el interlocutor ya tiene — como principio de diseño: → El documento no da respuestas: hace preguntas que llevan a ellas → Cada sección abre con una pregunta socrática en display type → Los datos son las respuestas que emergen de la pregunta → La conclusión: el conocimiento que el lector ya sabía pero no podía articular hasta este momento",
    "niches": [
      "Escuelas de filosofía aplicada y ethics en business",
      "Consultoras de innovación que trabajan con method socrático",
      "Programas de educación ejecutiva con base en humanidades",
      "Abogados y mediadores con pensamiento argumentativo de élite"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Escuelas de filosofía aplicada y ethics en business",
    "msdSpecs": {
      "paletteNote": "Philosophy Departments, Socratic Method, Debate Training",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Thesis/Antithesis columns, Socratic dialog,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#4A0E0E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#1B4F8A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "131",
    "code": "EST-131",
    "name": "TALMUDIC COMMENTARY ARCHITECTURE",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €9,997 · Bundle €9,997",
    "minPriceEur": 3497,
    "prompt": "El layout talmúdico como sistema de presentación de datos con múltiples capas de análisis y comentario simultáneas en una página: ARQUITECTURA TALMÚDICA DE PÁGINA: La página del Talmud tiene una estructura de marcos concéntricos: COLUMNA CENTRAL (Mishná + Gemará): → El texto original del análisis (la 'ley' del documento) → Tipografía: serif semi-bold en negro #1A1A1A → Ancho: 40% del ancho total de la página → El argumento central, la propuesta, la tesis principal COLUMNA INTERIOR IZQUIERDA (Rashi): → El comentario clásico de primer nivel (Rashi, siglo XI) → Tipografía: 'script Rashi' (cursiva cuadrada hebrea) reinterpretada como tipografía serif cursiva más pequeña (9pt) → La interpretación standard del argumento central COLUMNA INTERIOR DERECHA (Tosafot): → Los comentarios de los escoliastas posteriores (Baalei Tosafot) → Tipografía: 8pt sans-serif, perspectiva alternativa → Las objeciones, matices y perspectivas divergentes MÁRGENES EXTERIORES (Comentarios modernos): → Los comentarios más recientes y aplicaciones contemporáneas → Tipografía: 7pt, datos más granulares y referencias SOPORTE PERGAMINO HEBREO: → Color: #F2E8D4 (vitela del Talmud de Vilna, 1835) → Líneas de pautado: trazos horizontales de 0.25px en #C8B896 → Encuadernación visible: spine del códice en el margen interior",
    "niches": [
      "Instituciones académicas judías (Yeshivot, universidades)",
      "Firmas legales con tradición judía en argumentación jurídica",
      "Think tanks de análisis de textos complejos y jurisprudencia",
      "Cualquier organización que requiera análisis multi-perspectiva"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Instituciones académicas judías (Yeshivot, universidades)",
    "msdSpecs": {
      "paletteNote": "Vellum/Multi-Com.",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Central column + 3 commentary rings, Talmudic",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#C8B896",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "132",
    "code": "EST-132",
    "name": "CONFUCIAN ANALECTS EXECUTIVE",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,497 · Bundle €8,497",
    "minPriceEur": 2997,
    "prompt": "El sistema de pensamiento confuciano y la tradición de la escritura clásica china como sistema de diseño para documentos de gobernanza organizacional y liderazgo de largo plazo: ESTRUCTURA ANALECTA: Cada 'analecta' es una unidad de pensamiento breve y completa: → Formato: 'El Maestro dijo: [enseñanza]' → En el documento: 'El análisis muestra: [dato]' → Seguido de: El contexto y la aplicación del dato → Sin argumento de autoridad: La verdad se sostiene sola SISTEMA DE ESCRITURA CLÁSICA CHINA: El wenyan (文言) — chino clásico literario — como capa visual: → Caracteres chinos clásicos de alta complejidad (8+ trazos) como ornamentación de sección y elementos decorativos → Caligrafía kaishu (楷書 — estilo regular) para máxima legibilidad → Caligrafía xingcao (行草 — semi-cursiva) para elementos artísticos PAPEL XUAN CHINO: El papel xuan (宣纸) — el papel de arroz de alta calidad usado por los calígrafos chinos durante 1,700 años — como soporte: → Color: #F2EAD8 (papel de arroz sin blanquear, ligeramente cálido) → Textura: Fibras de corteza de árbol mucong + esparto de arroz → Absorción de tinta: La mancha de tinta que se expande al contacto con el papel (bokashi) como efecto decorativo controlado",
    "niches": [
      "Empresas chinas y coreanas en comunicación corporativa de élite",
      "Escuelas de management con enfoque asiático (CEIBS, INSEAD Asia)",
      "Fondos de inversión con estrategia en Asia-Pacífico",
      "Organizaciones que aplican principios confucianos al liderazgo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas chinas y coreanas en comunicación corporativa de élite",
    "msdSpecs": {
      "paletteNote": "Chinese Executive Education, Confucian Leadership, Asia Business",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Vertical text mode, Analects structure,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "133",
    "code": "EST-133",
    "name": "VEDIC YANTRA SACRED GEOMETRY",
    "collection": "UHT Entrega 2 (112-136)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los yantras de la tradición védica como sistema de composición visual de máxima complejidad geométrica y significado espiritual: SRI YANTRA COMO ESTRUCTURA CENTRAL: El Sri Yantra (श्री यन्त्र) — la forma geométrica más venerada del hinduismo — como elemento visual central de portadas: → 5 triángulos apuntando hacia abajo (shakti/femenino) → 4 triángulos apuntando hacia arriba (shiva/masculino) → Sus intersecciones crean 43 triángulos menores → 3 círculos concéntricos de pétalos de loto → Cuadrado exterior con 4 puertas cardinales Cada uno de estos elementos como contenedor de datos: → Triángulos centrales: El bindu — el dato/insight más esencial → Capas de triángulos: Los niveles de análisis del dato → Pétalos de loto: Las 8 o 16 dimensiones del análisis → Bhupura (cuadrado exterior): El marco de referencia del proyecto MANDALA COMO LAYOUT: El mandala tibeto-budista/hindú como sistema de layout radial: → Centro (bindu): La tesis central del documento → Primer anillo: El análisis de primer orden → Segundo anillo: El análisis de segundo orden → Tercer anillo: El contexto y referencias → Periferia: Las aplicaciones prácticas",
    "niches": [
      "Empresas tecnológicas indias de máximo nivel (TCS, Infosys, HCL)",
      "Organizaciones de yoga, ayurveda y medicina tradicional india",
      "Marcas de lujo con expansión en mercado indio",
      "Consultoras de innovación con filosofía de sistemas complejos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas tecnológicas indias de máximo nivel (TCS, Infosys, HCL)",
    "msdSpecs": {
      "paletteNote": "Yantra/Vibrant",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Sri Yantra geometry, 9 interlocking triangles,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EBD6",
      "surface": "#EADBC0",
      "card": "#FBF5E8",
      "text": "#291D12",
      "mutedText": "#6B523A",
      "accent": "#CC0000",
      "accentSecondary": "#B4832C",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "137",
    "code": "EST-137",
    "name": "PLASMA PHYSICS TOKAMAK FIELD",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "La física del plasma y la ingeniería del tokamak como sistema de diseño visual para documentos que trabajan con energía organizacional extrema, potencial máximo y confinamiento estratégico: GEOMETRÍA TOROIDAL COMO ESTRUCTURA: El tokamak es un toroide — una dona tridimensional — cuya sección transversal circular contiene el plasma. En el documento: → Vista de sección transversal del toroide como layout de página: El círculo exterior = El perímetro del análisis completo El círculo interior = El núcleo del argumento central El espacio entre ambos = La zona de plasma = Los datos activos → Vista superior del tokamak (top-down): El sistema de campos magnéticos como grid circular de referencia → Vista lateral 3D en perspectiva isométrica: La arquitectura completa del sistema como mapa del proyecto PLASMA VISUALIZATION: El plasma confinado — visible en los tokamaks como filamentos de luz azul-blanca enroscados en el toroide — como sistema visual de flujo de datos: → Filamentos de plasma: Líneas de flujo de datos en gradiente desde #FF4400 (plasma caliente, datos críticos) a #00AAFF (plasma frío, datos contextuales) → Instabilidades MHD: Perturbaciones en los filamentos = Riesgos y disrupciones del sistema → Modo de alta confinamiento (H-mode): El estado de máximo rendimiento = La zona de datos de mayor valor → Disrupciones: Colapso del plasma = Crisis del sistema CAMPO MAGNÉTICO COMO ESTRUCTURA ORGANIZATIVA: Los campos magnéticos toroidales y polooidales del tokamak como estructura de jerarquía del documento: → Campo toroidal (horizontal): El flujo principal de la narrativa → Campo poloidial (vertical): Los argumentos de soporte → Campo helicoidal resultante: La síntesis estratégica emergente DIAGNÓSTICOS DE PLASMA COMO VISUALIZACIONES: Los instrumentos de diagnóstico del plasma — tomografía de rayos X suaves, reflectometría, sondas de Langmuir — como sistema de visualización de datos desde múltiples perspectivas: → Cada diagnóstico = Una perspectiva analítica diferente → La triangulación de diagnósticos = La síntesis final",
    "niches": [
      "ITER, EUROfusion, Fusion for Energy en comunicación externa",
      "Startups de fusión nuclear (Commonwealth Fusion, TAE, Helion)",
      "Ministerios de energía y organismos reguladores nucleares",
      "Fondos de inversión en energía de fusión y deep energy tech"
    ],
    "idealProducts": [
      "Whitepapers de estrategia energética a largo plazo",
      "Decks de inversión para startups de fusión nuclear",
      "Informes de investigación para laboratorios nacionales",
      "Planes estratégicos de transformación energética"
    ],
    "buyerProfile": "ITER, EUROfusion, Fusion for Energy en comunicación externa",
    "msdSpecs": {
      "paletteNote": "Heat Gradient/Blue",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Toroidal layout, plasma filaments, magnetic",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000015",
      "surface": "#000015",
      "card": "#0044FF",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#0044FF",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #0044FF33",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "138",
    "code": "EST-138",
    "name": "SEISMIC STRATIGRAPHIC SECTION",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Las secciones sísmicas de reflexión de la exploración petrolífera y gasística como sistema visual para documentos que trabajan con profundidad histórica, estratificación de datos y prospección de oportunidades no visibles en la superficie: SECCIÓN SÍSMICA COMO LAYOUT: La sección sísmica es una imagen de ondas de sonido reflejadas en las discontinuidades del subsuelo — cada reflector es una interfaz entre rocas de diferente densidad. En el documento: → Eje horizontal (CDP — Common Depth Point): La extensión espacial o temporal del análisis → Eje vertical (TWT — Two-Way Travel Time): La profundidad del análisis histórico o estratégico → Reflectores sísmicos: Las discontinuidades estratégicas clave (cambios de mercado, disruptores, inflexiones históricas) → Ondas sísmicas: Los datos que rebotan en las discontinuidades SISTEMA DE REFLECTORES ESTRATÉGICOS: Los reflectores sísmicos — líneas horizontales que indican cambios litológicos — como sistema de separación temporal: → Reflector de máxima amplitud (bright spot): El dato más relevante de la historia estratégica del cliente → Pinch-out: El final de una unidad estratégica (fin de era) → Unconformidad: La ruptura estratigráfica = La disrupción del mercado que cambió todo → Fallas geológicas: Las crisis que desplazaron los estamentos ATRIBUTOS SÍSMICOS COMO DATOS: Los atributos sísmicos derivados (amplitud, frecuencia, fase, AVO) como capas de análisis adicional sobre el dato base: → Amplitud instantánea: La magnitud del impacto de cada evento → Frecuencia instantánea: La velocidad de cambio del mercado → Fase instantánea: La coherencia de la estrategia → AVO (Amplitude vs Offset): El potencial confirmado vs el potencial teórico de cada oportunidad",
    "niches": [
      "Compañías de oil & gas en exploración (Shell, BP, Total)",
      "Empresas de servicios sísmicos (CGG, TGS, PGS)",
      "Consultoras de geociencias y exploración mineral",
      "Fondos de inversión en recursos naturales y energía"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Compañías de oil & gas en exploración (Shell, BP, Total)",
    "msdSpecs": {
      "paletteNote": "Oil & Gas Exploration, Seismic Analysis, Petroleum Geology",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Stratigraphic layers, seismic wiggle traces,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A0A28",
      "surface": "#1A0A28",
      "card": "#1A1A1A",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#0D47A1",
      "accentSecondary": "#B45309",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #0D47A1",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "139",
    "code": "EST-139",
    "name": "FLUID DYNAMICS TURBULENCE ATLAS",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "La dinámica de fluidos computacional (CFD) y las visualizaciones de turbulencia como sistema de diseño para documentos que trabajan con sistemas complejos, flujos de información y caos determinista: LEONARDO DA VINCI COMO PUNTO DE PARTIDA: Da Vinci fue el primero en estudiar y dibujar sistemáticamente la turbulencia del agua. Sus cuadernos (Codex Leicester) muestran vórtices, remolinos y cascadas con precisión científica y belleza artística simultáneas. Este estilo comienza donde Da Vinci lo dejó: → Estilo de sketch: Líneas de tinta sobre papel amarillento → Precisión científica: Cada vórtice matemáticamente correcto → Anotaciones de Da Vinci: Texto en escritura especular (de derecha a izquierda) como elementos decorativos marginales CFD VISUALIZATION SYSTEM: Las visualizaciones de CFD moderno — imágenes de supercomputadora de flujos de aire, agua y gases — como paleta visual: → Streamlines: Las líneas de flujo que siguen el campo de velocidad — representando el flujo de la estrategia → Vorticity: Las zonas de rotación — los centros de innovación → Pressure distribution: El mapa de presiones — las tensiones del mercado sobre el sistema → Velocity magnitude: La velocidad del flujo — el ritmo de ejecución en cada zona del proyecto NÚMEROS DE REYNOLDS: El número de Reynolds (Re = ρvL/μ) determina si un flujo es laminar (ordenado) o turbulento (caótico). En el documento: → Flujo laminar (Re < 2300): Las secciones de análisis ordenado, predecible y controlable — diseño limpio y estructurado → Flujo turbulento (Re > 4000): Las secciones de complejidad, disrupción y caos — diseño más expresivo y orgánico → Transición (2300 < Re < 4000): Las secciones de cambio — diseño en tensión entre orden y caos",
    "niches": [
      "Empresas aeroespaciales (Airbus, Boeing) en comunicación R&D",
      "Laboratorios de hidrodinámica y aerodinámica computacional",
      "Consultoras de ingeniería de fluidos y termofluidos",
      "Startups de movilidad urbana y vehículos autónomos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas aeroespaciales (Airbus, Boeing) en comunicación R&D",
    "msdSpecs": {
      "paletteNote": "CFD Rainbow",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Streamline flow, turbulence vorticity,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#00FFFF",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "140",
    "code": "EST-140",
    "name": "HADAL ZONE DEEP OCEAN PRESSURE",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La zona hadal del océano profundo — los sistemas de fosas submarinas por debajo de los 6,000 metros — como sistema de diseño para documentos que trabajan en espacios de mercado inexplorados, de alta presión competitiva y con ecosistemas de datos únicos e irrepetibles: COLUMNA DE AGUA COMO JERARQUÍA: La columna de agua oceánica dividida en zonas como sistema de profundidad analítica: → Zona epipelágica (0-200m): La superficie del mercado, lo visible y conocido por todos → Zona mesopelágica (200-1,000m): El análisis intermedio, la zona del crepúsculo donde la luz es escasa → Zona batipelágica (1,000-4,000m): El análisis profundo, en oscuridad casi total pero con vida intensa → Zona abisopelágica (4,000-6,000m): Los insights más profundos, donde la presión es extrema pero la competencia nula → Zona hadal (6,000-11,000m): Los oportunidades absolutamente únicas, de acceso casi imposible pero de valor extraordinario BIOLUMINISCENCIA ESTRATÉGICA: En la oscuridad profunda, el 90% de los organismos producen su propia luz. Los datos más valiosos en zonas oscuras del mercado brillan por sí solos: → Datos de alta relevancia: Orbs de bioluminiscencia en verde-azul (#00FF88 → #00AAFF) sobre fondo negro absoluto → Datos de soporte: Puntitos de dinoflagelados en el fondo → La profundidad del análisis: Determinada por la intensidad de la oscuridad del fondo (más negro = más profundo) PRESIÓN COMO DATO VISUAL: La presión hadal se visualiza como distorsión y compresión: → Elementos tipográficos ligeramente comprimidos verticalmente en secciones de máxima profundidad analítica → Las fuentes se vuelven más condensadas según la profundidad → Los espaciados se reducen: la presión comprime el espacio",
    "niches": [
      "Organizaciones oceanográficas (NOAA, MBARI, Ifremer, JAMSTEC)",
      "Empresas de exploración submarina y minería oceánica",
      "Consultoras de estrategia en mercados de nicho extremo",
      "Fondos de inversión en blue economy y tecnología oceánica"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Organizaciones oceanográficas (NOAA, MBARI, Ifremer, JAMSTEC)",
    "msdSpecs": {
      "paletteNote": "Oceanography, Deep Sea Exploration, Marine Research",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Hadal zone darkness, bioluminescent particles,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000308",
      "surface": "#000308",
      "card": "#001A2E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#00AAFF",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "141",
    "code": "EST-141",
    "name": "SUPERNOVA REMNANT EXPLOSION MAP",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los remanentes de supernova — la Nebulosa del Cangrejo (Messier 1), la Nebulosa de Cassiopeia A, el Remanente de Tycho — como sistema visual de documentos que trabajan con disruption, transformación radical y creación desde la destrucción: MORFOLOGÍA DEL REMANENTE: Un remanente de supernova tiene capas concéntricas que se expanden: → ZONA DE CHOQUE HACIA ADELANTE (Forward shock): El frente de expansión — la vanguardia de la disruption, el mercado aún no alcanzado. Color: #FFFFFF → #88AAFF (choque frío) → ZONA DE CONTACTO (Contact discontinuity): La frontera entre el material expulsado y el medio interestelar = la zona de transición entre el viejo y nuevo paradigma → INTERIOR DEL REMANENTE: El material enriquecido en elementos pesados = Los activos estratégicos únicos post-disruption Color: #FF4400 → #FF8800 → #FFCC00 (plasma caliente) → ESTRELLA DE NEUTRONES CENTRAL (Pulsar): El core compacto superviviente = La empresa/equipo que sobrevive la disruption y aprovecha el caos. Punto de luz máximo en el centro. ONDAS DE CHOQUE DE RAYLEIGH-TAYLOR: Las inestabilidades de Rayleigh-Taylor en la zona de contacto crean dedos de material más denso que penetran en el material menos denso — estructuras fractales de extraordinaria belleza. En el documento: las zonas de transición entre secciones tienen estos patrones fractales como separadores únicos. COMPOSICIÓN ELEMENTAL COMO DATOS: Los remanentes de supernova muestran distribución de elementos: → Oxígeno (azul): Los datos de eficiencia y procesos → Silicio (verde): Los datos de materiales y activos físicos → Azufre (amarillo): Los datos de energía y transformación → Hierro (rojo): Los datos más pesados y valiosos",
    "niches": [
      "Consultoras de transformación radical y destrucción creativa",
      "Startups de disruption que quieren narrativa de poder absoluto",
      "Fondos de venture capital con enfoque en disruption sistémica",
      "Observatorios astronómicos en comunicación con patrocinadores"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Consultoras de transformación radical y destrucción creativa",
    "msdSpecs": {
      "paletteNote": "Nova Colors",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Supernova remnant shells, shock fronts,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000008",
      "surface": "#000008",
      "card": "#0033AA",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF2200",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF220033",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "142",
    "code": "EST-142",
    "name": "MAGNETIC RESONANCE SPECTROSCOPY",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La espectroscopía de RMN y la imagen por resonancia magnética (MRI) como sistema visual de documentos de diagnóstico organizacional de máxima precisión científica: ESPECTRO RMN COMO VISUALIZACIÓN: El espectro de RMN de ¹H (protón) tiene una estructura característica: → Eje X (desplazamiento químico, ppm): La escala de análisis estratégico del documento → Eje Y (intensidad): La magnitud de cada dato analizado → Picos (peaks): Los indicadores clave de cada dimensión → Multiplicidad de picos (singlete, doblete, triplete): El nivel de interacción del dato con su entorno estratégico → Constante de acoplamiento (J): La fuerza de la relación entre datos interdependientes → Integración de picos: La proporción cuantitativa de cada dato MRI ANATOMICAL SECTIONS: Las secciones anatómicas de MRI — cortes axiales, coronales y sagitales del cuerpo humano — como metáfora de sección del sistema: → Corte axial (transversal): Vista del presente → Corte coronal (frontal): Vista de las relaciones laterales → Corte sagital (lateral): Vista del desarrollo temporal Cada tipo de corte como perspectiva analítica en el documento.",
    "niches": [
      "Hospitales universitarios y centros de diagnóstico por imagen",
      "Empresas farmacéuticas en análisis de estructura molecular",
      "Startups de diagnóstico médico por IA",
      "Laboratorios de química analítica y control de calidad"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Hospitales universitarios y centros de diagnóstico por imagen",
    "msdSpecs": {
      "paletteNote": "Medical Imaging, MRI Centers, Molecular Analysis",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tomography slices, spectral peaks, tissue",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF4444",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "143",
    "code": "EST-143",
    "name": "AVALANCHE DYNAMICS RISK ATLAS",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La ciencia de nieve y avalanchas — la nivología y la mecánica de falla de la nieve — como sistema visual para documentos de gestión de riesgo sistémico, crisis management y análisis de puntos de falla en organizaciones y mercados: MAPA TOPOGRÁFICO ALPINO: Los mapas topográficos de alta montaña con superposición de zonas de riesgo de avalancha como base del layout: → Curvas de nivel en escala de grises (#4A4A4A sobre #F5F5F0) → Zonas de salida (starting zone): Rojo intenso (#CC0000) → Zonas de trayectoria (track): Naranja (#FF6600) → Zonas de depósito (runout zone): Amarillo (#FFCC00) → Zonas de seguridad (safe zones): Verde (#2D8B2D) PERFILES DE NIEVE (Snow Profiles): Los perfiles estratigráficos de la nieve — capas de diferentes texturas y densidades que se acumulan después de cada nevada — como visualización de capas de datos históricos: → Cada capa = Un período temporal del análisis → Textura de la capa = La calidad del dato en ese período → Capa débil (weak layer): La vulnerabilidad estratégica oculta → Costra de hielo (ice crust): La resistencia al cambio → Nieve reciente (recent snowfall): Los datos más frescos ESCALA EUROPEA DE PELIGRO DE AVALANCHA: La escala de 5 niveles (1-Débil a 5-Muy alto) como sistema de clasificación de riesgos estratégicos: → Nivel 1 (verde): Riesgo operativo mínimo → Nivel 2 (amarillo): Riesgo moderado a gestionar → Nivel 3 (naranja): Riesgo considerable — acción requerida → Nivel 4 (rojo): Riesgo alto — protocolo de crisis activado → Nivel 5 (negro): Riesgo muy alto — situación crítica",
    "niches": [
      "Empresas de gestión de riesgo sistémico y enterprise risk",
      "Aseguradoras y reaseguradoras de grandes riesgos catastróficos",
      "Consultoras de crisis management y business continuity",
      "Instituciones financieras para stress testing y riesgo sistémico"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de gestión de riesgo sistémico y enterprise risk",
    "msdSpecs": {
      "paletteNote": "Snow/Alert Red",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Topographic hazard maps, avalanche paths,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4A4A4A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "144",
    "code": "EST-144",
    "name": "PARAMETRIC COMPUTATIONAL ARCHITECTURE",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "La arquitectura paramétrica y la morfogénesis computacional como sistema de diseño de documentos cuya forma emerge de los datos que contienen — no al revés: SUPERFICIES NURBS Y DOUBLY-CURVED: Las superficies de curvatura doble — imposibles antes del CAD — como base del diseño de página: → Superficies de curvatura gaussiana positiva (domos): Las secciones de máxima densidad de datos → Superficies de curvatura gaussiana negativa (sillas de montar): Las secciones de transición y análisis comparativo → Superficies de curvatura cero (cilindros): Las secciones de contenido lineal y narrativo → Superficies de curvatura variable: Las secciones de análisis multidimensional GRASSHOPPER/RHINO AESTHETIC: El aspecto de los wireframes y renders de Rhinoceros+Grasshopper como vocabulario visual del documento: → Wireframe de malla poligonal en líneas finas sobre fondo oscuro → Isolíneas de curvatura en colores espectrales sobre la superficie → Análisis estructural: mapa de tensiones en gradiente de color → Deconstrucción del volumen en paneles: cada panel = un dato PATTERN MORPHOGENESIS: Los patrones que emergen de algoritmos de morfogénesis aplicados a la arquitectura (como el sistema de paneles hexagonales del Beijing Aquatics Center o las teselaciones de Gehry): → Voronoi relajado: Paneles orgánicos de área similar variable → Triangulación de Delaunay: Red de triángulos estructurales → Honeycomb optimization: Hexágonos de radio variable según datos → Tensegrity: Estructuras de tensión e integridad como redes",
    "niches": [
      "Estudios de arquitectura paramétrica (Zaha Hadid Architects)",
      "Empresas de ingeniería estructural avanzada (Arup, Buro Happold)",
      "Escuelas de arquitectura de vanguardia (AA London, SCI-Arc)",
      "Empresas de fabricación digital y construcción robotizada"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Estudios de arquitectura paramétrica (Zaha Hadid Architects)",
    "msdSpecs": {
      "paletteNote": "Parametric Architecture, Zaha Hadid Style, Computational Design",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "NURBS surfaces, parametric grid, ZHA style",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#0A0A12",
      "surface": "#0A0A12",
      "card": "#1A1A2E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4444FF",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "145",
    "code": "EST-145",
    "name": "UNDERGROUND BUNKER CLASSIFIED",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los documentos de inteligencia clasificada y los manuales de operaciones especiales como sistema de diseño para documentos ejecutivos de máxima confidencialidad y autoridad operativa: SISTEMA DE CLASIFICACIÓN: → UNCLASSIFIED: Fondo blanco, texto negro, sin marcadores → CONFIDENTIAL: Banda azul (#003087) en cabecera y pie → SECRET: Banda roja (#CC0000) en cabecera y pie → TOP SECRET: Banda naranja (#FF6600) en cabecera y pie → TOP SECRET//SCI: Banda amarilla (#FFD700) — el nivel máximo Cada sección del documento tiene su propio nivel de clasificación marcado individualmente en el margen. CONTROL DE COPIA: → COPY 1 OF [N]: Numeración de copia en cada página → Número de registro del documento en cabecera → Fecha de desclasificación (DECLASSIFY ON:) → Marca de agua de propietario (EYES ONLY) → Control de página: Página X de Y en cada hoja TIPOGRAFÍA GUBERNAMENTAL: → Courier New o Source Code Pro: La fuente de las mecanografías clasificadas, las transmisiones cifradas y los cables → Texto en uppercase para clasificaciones y encabezados → Espacio de 1.5 líneas (estándar de mecanografía administrativa) → Márgenes exactos de 2.54cm (1 pulgada) por todos lados MATERIAL DE BUNKER: → Hormigón armado (#808080) como textura de fondo opcional → Acero galvanizado para bordes y separadores → Pantallas de terminal verde fósforo para datos en tiempo real → Sellos de validación con tinta roja y fecha",
    "niches": [
      "Empresas de defensa y seguridad nacional",
      "Consultoras de inteligencia competitiva y contrainteligencia",
      "Bufetes de abogados especializados en secretos comerciales",
      "Fondos de capital privado con información comercialmente sensible"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de defensa y seguridad nacional",
    "msdSpecs": {
      "paletteNote": "Classified Red/Black",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Classification banners (TOP SECRET), redacted",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF6600",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FF660033",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "146",
    "code": "EST-146",
    "name": "CAVE PAINTING PALAEOLITHIC REVIVAL",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "El arte parietal paleolítico — pinturas rupestres de Lascaux, Altamira, El Castillo y Chauvet — como sistema de diseño para documentos que buscan la comunicación más directa, primitiva y poderosa posible con el lector: SOPORTE PARIETAL DIGITAL: La roca caliza de las cuevas como soporte documental: → Textura: Roca caliza beige-gris con irregularidades naturales (#C8B896, #B0A07A, #8A7860 según la zona) → Superficie: No plana — micro-relieve de la roca viva → Protuberancias: Los artistas paleolíticos usaban bultos naturales de la roca para dar volumen a los animales — las irregularidades de la textura son un elemento compositivo, no un defecto → Oscuridad: Zonas de sombra profunda donde la cueva se recoge (gradiente #1A1008 en los bordes de cada 'panel') PIGMENTOS PALEOLÍTICOS: Los cuatro pigmentos del Paleolítico como paleta universal: → Carbón vegetal (#1A1208): El negro de los contornos → Ocre amarillo (#C8860A): El amarillo de la tierra → Ocre rojo hematita (#8B2500): El rojo de la sangre vital → Manganeso (#4A3028): El marrón-violáceo de los contornos Cuatro pigmentos. Nada más. La restricción es el estilo. TÉCNICAS PALEOLÍTICAS COMO ESTILO VISUAL: → Trazo de carbón: Líneas de grosor variable e irregular → Soplado de pigmento: Manchas de color con bordes difusos → Grabado (incisión): Líneas de punto de una herramienta de piedra → Negativo de mano: Las manos en negativo como firma y marca → Perspectiva torsionada: Las mismas convenciones que el arte egipcio — la parte más informativa del animal, de frente NARRATIVA PALEOLÍTICA: Las pinturas rupestres no son decoración — son instrucciones: → Grupos de animales en movimiento: Los flujos de datos → Animales heridos con lanzas: Los puntos vulnerables del sistema → Trazos de conteo: Los datos numéricos en formato primitivo → La mano del artista: La firma de autoría del documento",
    "niches": [
      "Museos de prehistoria y arte paleolítico (Musée de l'Homme)",
      "Marcas de lujo que buscan posicionamiento de origen y autenticidad",
      "Consultoras de innovación que usan pensamiento de origen",
      "Editoriales de libros de arte prehistórico y antropología"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Museos de prehistoria y arte paleolítico (Musée de l'Homme)",
    "msdSpecs": {
      "paletteNote": "Prehistoric Art, Cave Paintings, Origins of Art",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Lascaux texture, cave wall surface, pigment",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1008",
      "surface": "#1A1008",
      "card": "#1A1208",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8A7860",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "147",
    "code": "EST-147",
    "name": "MONASTIC SCRIPTORIUM PRODUCTION",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "El proceso de producción del scriptorium medieval — el pautado del pergamino, la escritura carolina, la iluminación progresiva — como sistema de diseño para documentos que exhiben el proceso de su propia creación como valor añadido: EL PERGAMINO PAUTADO (Ruling): Los scriptoria pautaban el pergamino con una herramienta de metal o plomo antes de escribir — las líneas de guía eran visibles a través de la escritura como red de referencia. En el documento: → Líneas de pauta horizontales en #D4C4A8, opacity 0.3 → Líneas de margen verticales en #D4C4A8, opacity 0.2 → La escritura va sobre las líneas, visibles a través del texto MANOS DE COPISTA (Scribal Hands): Los distintos monjes-copistas tenían 'manos' identificables — estilos de letra ligeramente diferentes. En el documento: → Mano principal (Mano A): La voz del autor del documento → Mano de corrección (Mano B): Las notas de revisión en el margen → Mano de glosa (Mano C): Las aclaraciones interlineales Tres 'voces' tipográficas distintas, cada una con su propio peso y estilo, co-existiendo en la página. SECUENCIA DE PRODUCCIÓN COMO PROCESO VISIBLE: En un manuscrito medieval, la iluminación se hacía en fases: → Fase 1: Texto escrito, espacios en blanco para capitulares → Fase 2: Letras capitulares añadidas en rojo o azul → Fase 3: Decoración de marginales y knotwork → Fase 4: Aplicación de oro en polvo o hoja → Fase 5: Iluminación de color En el documento: secciones en diferentes 'fases' de completud como metáfora del estado de avance de cada área del proyecto.",
    "niches": [
      "Editoriales de libros de bibliofilia y ediciones de lujo",
      "Abadías y monasterios en comunicación corporativa contemporánea",
      "Artistas del libro y encuadernadores de alta gama",
      "Coleccionistas de manuscritos e instituciones de patrimonio"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Editoriales de libros de bibliofilia y ediciones de lujo",
    "msdSpecs": {
      "paletteNote": "Vellum/Ruled Lines",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Scriptorium pautado, multiple scribal hands,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F2E8D5",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#2C1A0A",
      "mutedText": "#52525B",
      "accent": "#003087",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "148",
    "code": "EST-148",
    "name": "MILITARY CAMPAIGN OPERATIONS ROOM",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "Los documentos de planificación de campaña militar — las órdenes de operaciones (OPORD), los planes de campaña, los mapas tácticos con overlays — como sistema de diseño para documentos de estrategia empresarial de máximo rigor y presión ejecutiva: MAPA DE CAMPAÑA CON OVERLAYS: Los mapas militares de campaña con acetatos de overlay superpuestos (cada acetato añade una capa de información: terreno, enemigo, propias fuerzas, inteligencia, logística) como sistema de capas: → Capa 0 (terreno): El mapa base de la situación de mercado → Overlay 1 (OPFOR): Las fuerzas enemigas = Los competidores → Overlay 2 (BLUFOR): Las propias fuerzas = El equipo propio → Overlay 3 (Intel): La inteligencia sobre el enemigo → Overlay 4 (Logistics): La cadena de suministro y recursos → Overlay 5 (Plan): Las líneas de avance y los objetivos ORDEN DE OPERACIONES (OPORD): La estructura de la OPORD de cinco párrafos como arquitectura de documento: → PÁRRAFO 1 — SITUACIÓN: El contexto estratégico completo 1a. Fuerzas enemigas (competidores y amenazas) 1b. Fuerzas propias y superiores (recursos y apoyos) 1c. Adjuntos y separados (partners y proveedores) → PÁRRAFO 2 — MISIÓN: El objetivo único y definitivo → PÁRRAFO 3 — EJECUCIÓN: El plan de acción detallado → PÁRRAFO 4 — APOYO: Logística y recursos necesarios → PÁRRAFO 5 — MANDO: Estructura de comando y comunicación SIMBOLOGÍA MILITARY STANDARD: Los símbolos del estándar NATO APP-6 (la simbología universal de las fuerzas militares de la alianza) como iconografía: → Unidades: Diamantes (aérea), óvalos (marina), rectángulos (tierra) → Enemigo: Rombos en rojo → Propio: Rectángulos en azul → Neutral: Verde, desconocido: amarillo",
    "niches": [
      "Empresas de defensa (Lockheed, Raytheon, BAE Systems)",
      "Consultoras de estrategia con metodología basada en Sun Tzu",
      "Academias militares en comunicación corporativa externa",
      "CEOs con background militar que aplican estrategia castrense"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de defensa (Lockheed, Raytheon, BAE Systems)",
    "msdSpecs": {
      "paletteNote": "Military Strategy, War Gaming, Campaign Planning",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Operations overlays, NATO symbols, grid ref,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#4A7A4A",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "149",
    "code": "EST-149",
    "name": "MASTER NAVIGATOR CELESTIAL CHART",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Las cartas celestes del período barroco — las planisferias, los astrolabios, los cuadros de meridianos — como sistema de diseño para documentos de orientación estratégica y navegación de largo plazo en mercados inciertos: CARTA CELESTE COMO MAPA ESTRATÉGICO: → Esfera celeste: El mercado en su totalidad → Constelaciones: Los clusters de oportunidades relacionadas → Magnitud estelar: El tamaño de los nodos = su importancia → Eclíptica: El camino del sol = La trayectoria estratégica óptima → Ecuador celeste: La línea de base del análisis → Meridianos y paralelos: El grid de referencia estratégica URANOMETRIA BAROQUE AESTHETIC: Las figuras mitológicas de las constelaciones de la Uranometria (Orión, Hércules, Casiopea) como elementos decorativos de máxima complejidad visual — grabados barrocos en cobre sobre papel amarillento con las estrellas superpuestas: → Grabado en cobre (engraving): Líneas de mátiz cruzado muy finas → Estrellas: Puntos de tamaño proporcional a la magnitud → Figuras mitológicas: Ilustraciones en estilo de grabado barroco → Texto: Nombres de estrellas en latín y griego transliterado ASTROLABIO COMO CALCULADORA VISUAL: El astrolabio — el instrumento más sofisticado de la ciencia medieval — como elemento visual de doble disco rotatorio: → Disco exterior (mater): El marco temporal del proyecto → Disco interior (rete): Las variables que se mueven → Alidada: El marcador del momento presente",
    "niches": [
      "Astilleros y compañías navieras con historia centenaria",
      "Academias navales en comunicación corporativa y fundraising",
      "Museos de navegación y ciencia (National Maritime Museum)",
      "Marcas premium con narrativa de exploración y conquista"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Astilleros y compañías navieras con historia centenaria",
    "msdSpecs": {
      "paletteNote": "Celestial Gold/Night",
      "typographyNote": "Barlow Condensed (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Star chart circles, constellation lines,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EDD7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#1A1228",
      "mutedText": "#52525B",
      "accent": "#CC2200",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "150",
    "code": "EST-150",
    "name": "LINGUISTIC TREE DIAGRAM SYSTEM",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La lingüística formal — los árboles de parsing chomskianos, los grafos de dependencia de la lingüística de corpus, las redes semánticas de la inteligencia artificial lingüística — como sistema de diseño para documentos que trabajan con arquitecturas de información de máxima complejidad estructural: ÁRBOL SINTÁCTICO COMO JERARQUÍA: → Nodo raíz (S — Sentence): El objetivo estratégico del documento → NP (Noun Phrase): Las entidades del análisis → VP (Verb Phrase): Las acciones y procesos → PP (Prepositional Phrase): Las relaciones contextuales → Hojas del árbol (terminales): Los datos específicos Cada sección del documento es un 'árbol' independiente que se conecta con los demás en el árbol global del documento. GRAFO DE DEPENDENCIAS: En lingüística de dependencias, las palabras se conectan directamente con sus dependientes — sin nodos intermedios. En el documento: Los datos se conectan directamente con sus fuentes y consecuencias, sin categorías intermedias. → Arco de dependencia: Curva sobre la línea de texto → Etiqueta de relación: El tipo de relación (causa, efecto, etc.) → Dirección del arco: Quién depende de quién IPA (INTERNATIONAL PHONETIC ALPHABET): El Alfabeto Fonético Internacional — los 107 símbolos que representan todos los sonidos posibles del lenguaje humano — como sistema de iconografía especial de sección y anotación.",
    "niches": [
      "Departamentos de lingüística en universidades de primera línea",
      "Empresas de NLP e IA de procesamiento del lenguaje natural",
      "Consultoras de comunicación y narrativa organizacional",
      "Tecnología educativa especializada en aprendizaje de idiomas"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Departamentos de lingüística en universidades de primera línea",
    "msdSpecs": {
      "paletteNote": "Linguistics, NLP, Language Documentation",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Linguistic tree diagrams, Chomsky hierarchy,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#050608",
      "surface": "#0C0F14",
      "card": "#121721",
      "text": "#F0FDF4",
      "mutedText": "#86EFAC",
      "accent": "#003087",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #00308733",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "151",
    "code": "EST-151",
    "name": "SEMIOTIC SIGN SYSTEM ANALYSIS",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La semiótica estructural de Saussure-Hjelmslev y la semiótica triádica de Peirce como sistema de diseño para documentos que trabajan con el análisis de sistemas de significado y comunicación organizacional: TRÍADA PEIRCEANA COMO ESTRUCTURA: El signo de Peirce tiene tres elementos en relación triádica: → REPRESENTAMEN (El signo físico): La superficie visible del dato → OBJETO (Lo que el signo representa): La realidad a la que apunta el dato → INTERPRETANTE (El efecto del signo): La acción o cambio que el dato produce en quien lo recibe En el documento: Cada dato se presenta en estas tres dimensiones simultáneamente — en tres columnas o tres capas superpuestas. CUADRADO SEMIÓTICO DE GREIMAS: El cuadrado semiótico — la estructura de cuatro términos que muestra las relaciones de oposición, contradicción y complemento entre conceptos — como framework de análisis estratégico: → Término positivo ←→ Término negativo (contradicción) → Término positivo ↕ No-negativo (implicación) → Término negativo ↕ No-positivo (implicación) → No-positivo ←→ No-negativo (subcontradición) CÓDIGO DE BARTHES COMO SISTEMA DE ANOTACIÓN: Los cinco códigos de lectura de S/Z de Barthes como sistema de annotación de los datos del documento: → Código hermenéutico (HER): Las preguntas abiertas del análisis → Código proairético (ACT): Las acciones y sus consecuencias → Código semántico (SEM): Los significados connotativos → Código simbólico (SYM): Los pares de oposición binaria → Código cultural (REF): Las referencias al saber cultural",
    "niches": [
      "Departamentos de ciencias de la comunicación universitarios",
      "Agencias de semiótica aplicada al branding (como Semiotix)",
      "Consultoras de cultura organizacional y cambio de significado",
      "Marcas que quieren analizar sus propios sistemas de signos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Departamentos de ciencias de la comunicación universitarios",
    "msdSpecs": {
      "paletteNote": "Sign/Semiotic",
      "typographyNote": "Plus Jakarta Sans (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Peirce triad layout, semiotic square grid,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "152",
    "code": "EST-152",
    "name": "CRYPTOGRAPHIC CIPHER MANUSCRIPT",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "La historia de la criptografía — desde el cifrado del César hasta la máquina Enigma, desde los cifrados polialfabéticos de Vigenère hasta la criptografía de clave pública RSA — como sistema de diseño para documentos cuyo valor es proporcional a la dificultad de acceso a su contenido: EL MANUSCRITO VOYNICH COMO REFERENTE: → Soporte de vitela envejecida (#F0E4C8) con manchas de tiempo → Texto en 'script Voynich': caligrafía redonda de trazo suave en tinta de carbón sobre el pergamino vellum → Ilustraciones botánicas de plantas imposibles: Raíces antropomórficas, flores de colores desconocidos como separadores de sección e ilustraciones de margen → Diagramas astronómicos con estrellas unidas por líneas → Figuras humanas en bañeras de líquido verde (sección balneológica) → Texto dispuesto en espirales, en círculos y en columnas MÁQUINA ENIGMA COMO LAYOUT: La máquina Enigma — con sus tres rotores intercambiables y el tablero de clavijas — como sistema visual de permutaciones: → Los rotores como discos rotativos de clasificación de datos → El tablero de clavijas como red de conexiones entre datos → La sustitución polialfabética como sistema de codificación visual de niveles de confidencialidad HASH Y FIRMA DIGITAL: Los sistemas de criptografía moderna — el SHA-256, el RSA, la firma digital — como elementos visuales de verificación: → Strings de hash en monoespaciada: La huella digital del documento → Clave pública/privada: El acceso controlado a secciones → Timestamp de blockchain: La prueba de inmutabilidad temporal",
    "niches": [
      "Empresas de ciberseguridad y criptografía aplicada",
      "Agencias de inteligencia en comunicación externa de reclutamiento",
      "Museos de historia de la criptografía y la computación",
      "Firmas de abogados especializadas en propiedad intelectual"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Empresas de ciberseguridad y criptografía aplicada",
    "msdSpecs": {
      "paletteNote": "Cryptography, Cipher History, Voynich Studies",
      "typographyNote": "Archivo (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Unknown script simulation, Enigma rotor,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#000000",
      "surface": "#000000",
      "card": "#2C1A08",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#8B3A20",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #8B3A2033",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "153",
    "code": "EST-153",
    "name": "STOCK TICKER TAPE ARCHIVE",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Las cintas de ticker de la Bolsa de Nueva York y el lenguaje visual del trading room histórico como sistema de diseño para documentos de análisis financiero de alta urgencia e impacto: CINTA DE TICKER COMO ELEMENTO VISUAL: Las cintas de papel de ticker — físicamente enrolladas sobre la máquina, con perforaciones de arrastre y texto impreso en tipografía de telegrama — como elemento visual de cabecera y separadores: → Papel de la cinta: #F5F0E0 ligeramente amarillento → Texto de ticker: Courier New en mayúsculas, muy condensado → Perforaciones: Círculos de 3px en los bordes superiores → Símbolo: 3-4 letras del ticker (AAPL, IBM, NYSE) → Precio: En formato antiguo (fracciones de 1/8 de dólar) → Volumen: En lotes de 100 acciones (abreviados) SALA DE TRADING HISTÓRICA: El piso de la Bolsa de Nueva York de los años 20-60 como estética: → Pizarras negras con cotizaciones en tiza blanca → Tubos neumáticos que transportan las órdenes → Teléfonos de baquelita negra como elementos decorativos → Cabinas de especialista con el logo del valor correspondiente ANÁLISIS TÉCNICO CHARTISTA: Los gráficos de barras y velas japonesas del análisis técnico como sistema de visualización de KPIs históricos: → Candlesticks: Verde (suba) y rojo (baja) en OHLC → Volumen: Barras inferiores de volumen de transacción → Medias móviles: Líneas suaves de MA20, MA50, MA200 → Soportes y resistencias: Líneas horizontales de precio clave",
    "niches": [
      "Bolsas de valores históricas en comunicación de aniversarios",
      "Gestoras de inversión con herencia histórica (Fidelity, Vanguard)",
      "Museos de historia financiera y del capitalismo",
      "Bancos de inversión en memorias históricas e informes centenario"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Bolsas de valores históricas en comunicación de aniversarios",
    "msdSpecs": {
      "paletteNote": "Ticker Tape/Yellow",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Old stock ticker tape, telegraph aesthetic,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1208",
      "surface": "#1A1208",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#00AA00",
      "accentSecondary": "#B45309",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #00AA00",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "154",
    "code": "EST-154",
    "name": "DIAMOND GRADING LABORATORY",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "Los laboratorios gemmológicos GIA, HRD y IGI — sus procesos de evaluación, sus certificados y sus sistemas de grading — como sistema de diseño para documentos de evaluación de activos de máximo valor: CERTIFICADO GIA COMO FORMATO DE DOCUMENTO: El certificado GIA tiene un diseño reconocible mundialmente: → Cabecera con logo y número de certificado en código de barras → Sección de resultados: Las 4C en tipografía de laboratorio → Diagrama de claridad: Mapa del diamante con sus inclusiones → Escala de proporciones: Las medidas exactas del diamante → Hologramas de seguridad y sellos de validación → Firma del gemmólogo evaluador DIAGRAMA DE CORTE DEL DIAMANTE: Las vistas técnicas del diamante — vista superior (tabla), vista lateral (perfil), vista inferior (culete) — como sistema de presentación de datos desde múltiples ángulos: → Cada faceta del diamante numerada y documentada → Ángulos de las facetas: La precisión del corte como dato → Porcentaje de profundidad y tabla: Los ratios de valor → Luz y refracción simulada: Los datos 'brillan' como facetas LAS 4C COMO SISTEMA DE MÉTRICAS: → CORTE (Cut: Poor→Fair→Good→Very Good→Excellent): La calidad de la ejecución del proyecto → COLOR (D→Z, de incoloro a amarillo): La pureza del análisis → CLARIDAD (FL→IF→VVS→VS→SI→I): La transparencia del dato → QUILATES (Carat weight): El volumen e impacto del dato",
    "niches": [
      "Joyerías de lujo y casas de diamantes (De Beers, Alrosa)",
      "Casas de subasta de joyería (Sotheby's Jewels, Christie's)",
      "Fondos de inversión en gemas como activos alternativos",
      "Consultoras de valoración de activos de lujo y coleccionables"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Joyerías de lujo y casas de diamantes (De Beers, Alrosa)",
    "msdSpecs": {
      "paletteNote": "Diamond Industry, Gemological Labs, Jewelry Certification",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "GIA certificate layout, 4C grid, facet",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#1A1A2E",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#D4AF37",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "155",
    "code": "EST-155",
    "name": "ACTUARIAL LIFE TABLE SYSTEM",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La ciencia actuarial — con sus tablas de mortalidad, sus cálculos de esperanza de vida y sus modelos de reservas matemáticas — como sistema de diseño para documentos de gestión del riesgo y planificación de largo plazo: TABLA DE VIDA (Life Table) COMO ESTRUCTURA: La tabla de vida actuarial tiene columnas estándar: → x: La edad (analogía: el momento del proyecto) → lx: Los supervivientes de 100,000 (los que llegan a cada fase) → dx: Las muertes en cada intervalo (las salidas del sistema) → qx: La probabilidad de morir (el riesgo en cada fase) → px: La probabilidad de sobrevivir (la probabilidad de éxito) → ex: La esperanza de vida restante (el runway del proyecto) Cada columna como una dimensión del análisis estratégico. CURVA DE SUPERVIVENCIA (Kaplan-Meier): La curva de supervivencia actuarial — que muestra la probabilidad de 'sobrevivir' en función del tiempo — como visualización del ritmo de retención, adopción y lealtad a lo largo del proyecto: → Eje X: El tiempo transcurrido del proyecto → Eje Y: La proporción de éxitos supervivientes → Escalones de la curva: Los eventos de deserción → Intervalos de confianza (95%): La zona de incertidumbre aceptable",
    "niches": [
      "Compañías de seguros de vida y reaseguradoras (Swiss Re, Munich Re)",
      "Fondos de pensiones y gestoras de activos de largo plazo",
      "Consultoras actuariales (Milliman, Towers Watson)",
      "Gobiernos en planificación de sistemas de seguridad social"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Compañías de seguros de vida y reaseguradoras (Swiss Re, Munich Re)",
    "msdSpecs": {
      "paletteNote": "Actuarial Blue/Grid",
      "typographyNote": "Outfit (Display) + Public Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Life table columns, survival curves,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#FAFAF5",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#1A1A1A",
      "mutedText": "#52525B",
      "accent": "#8B0000",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "156",
    "code": "EST-156",
    "name": "HAUTE COUTURE PATTERN CUTTING",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los patrones de corte de la alta costura parisina — los papeles manila con líneas de costura, muescas de alineación, marcas de piezas y anotaciones del modista — como sistema de diseño para documentos de precisión ejecutiva: PAPEL MANILA DE PATRÓN: → Fondo: Papel manila amarillo-gris (#D4C4A0) ligeramente texturado → Líneas de costura: Líneas discontinuas de 1px en negro (#1A1A1A) → Líneas de corte: Líneas sólidas de 1.5px ligeramente más oscuras → Muescas de alineación (notches): Pequeños triángulos en bordes → Marcas de grain line: Flecha doble indicando el hilo del tejido → Pliegues (tucks): Líneas paralelas convergentes con flecha → Puntadas de ojal: Marcas de posicionamiento exacto ANOTACIONES DEL MODISTA: Las anotaciones manuscritas del premier en el patrón — medidas, recordatorios, correcciones de toile — como sistema de notas: → Medidas en cm con caligraphy de modista (numérica, precisa) → Correcciones en rojo (el rouge de la revisión) → Indicaciones de tejido (soie/satin/crêpe) en el margen → Nombre del cliente y referencia del modelo en cartouche LAS PIEZAS DEL PATRÓN COMO LAYOUT: Un vestido de alta costura tiene entre 30 y 150 piezas de patrón. Cada pieza = Una sección del documento, con sus propias: → Marcas de posición relativa a las otras piezas → Indicación de cantidad (1×, 2×, 1× en bies) → Número de pieza y nombre descriptivo",
    "niches": [
      "Maisons de haute couture (Chanel, Dior, Valentino, Balenciaga)",
      "Escuelas de moda de primer nivel (Parsons, Central Saint Martins)",
      "Marcas de ready-to-wear que aspiran al posicionamiento couture",
      "Consultoras de moda y tendencia de nivel global"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Maisons de haute couture (Chanel, Dior, Valentino, Balenciaga)",
    "msdSpecs": {
      "paletteNote": "Haute Couture, Pattern Cutting, Fashion Atelier",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Pattern cutting markers, grain lines,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#D4AF37",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "157",
    "code": "EST-157",
    "name": "AUCTION HOUSE PROVENANCE RECORD",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,497 · Bundle €10,497",
    "minPriceEur": 3497,
    "prompt": "Los catálogos de las grandes casas de subastas — Sotheby's, Christie's, Phillips, Bonhams — como sistema de diseño para documentos que presentan activos de valor extraordinario con evidencia de provenance y rigor de atribución: FICHA CATALOGRÁFICA COMO UNIDAD DE DATOS: Cada lot del catálogo tiene una estructura estándar de 8 campos: → ARTISTA: Nombre, dates, nacionalidad en bold → TÍTULO: En cursiva, lugar y fecha de creación → MÉDIUM: Técnica sobre soporte, dimensiones exactas en cm e inches → CONDICIÓN: Estado de conservación (referencia al condition report) → PROVENANCE: La historia de propietarios desde el artista → EXPOSICIONES: Dónde ha sido expuesta la obra → LITERATURA: Las publicaciones donde aparece documentada → ESTIMACIÓN: El rango de precio esperado en la subasta FOTOGRAFÍA DE OBRA COMO ELEMENTO CENTRAL: La fotografía de la obra en el catálogo sigue convenciones precisas: → Fondo neutro gris (Munsell N5): El contexto neutro de evaluación → Luz difusa sin sombras duras: La obra en su mejor condición → Detalles de pincelada y firma: Las pruebas de autenticidad → Vista del reverso (verso): La documentación del soporte SISTEMA DE CONDICIÓN (Condition Report): → Outstanding: Obra en condición perfecta (equivalente: A+) → Excellent: Mínimas señales de envejecimiento (A) → Very Good: Ligeros signos de uso (B+) → Good: Restauraciones menores visibles (B) → Fair: Daños significativos pero controlados (C)",
    "niches": [
      "Casas de subasta en producción de catálogos de temporada",
      "Galerías de arte contemporáneo de máximo nivel",
      "Coleccionistas que documentan y valoran su colección",
      "Fondos de inversión en arte como activo alternativo"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Casas de subasta en producción de catálogos de temporada",
    "msdSpecs": {
      "paletteNote": "Grey/Provenance",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Auction lot structure, condition report,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#8B0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#6B6B6B",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "organic"
    }
  },
  {
    "id": "158",
    "code": "EST-158",
    "name": "HAUTE ANTIQUARIAN BOOK CATALOGUE",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los catálogos de librería antigua de alta gama — con sus fichas bibliográficas completas, sus colaciones de páginas y sus descripciones de encuadernación — como sistema de diseño para documentos que quieren comunicar el máximo de rigor, rareza y valor de colección: FICHA BIBLIOGRÁFICA COMO MODELO: La ficha de un incunable en el catálogo de Quaritch: → REFERENCIA: Número de lote en versalitas + año estimado → TÍTULO: En cursiva con la ortografía original del período → COLACIÓN: [a-z⁸ A-Z⁸...] — La descripción exacta de las hojas → ESTADO: COLLATION (perfect/1 leaf missing/marginal dampstaining) → ENCUADERNACIÓN: Descripción de la encuadernación contemporánea → PRECIO: En libras esterlinas, sin regateo TIPOGRAFÍA BIBLIOGRÁFICA: → Títulos: Tipografía de época (gótica para incunables, itálica humanística para el Renacimiento, romana para el Barroco) → Cuerpo: Garamond 10pt — la fuente del libro impreso del XVI → Referencias: Abreviaciones bibliográficas en versalitas (STC, ESTC, GW, BMC) como sistema de referencias verificables",
    "niches": [
      "Librerías de libro antiguo de máximo nivel (ILAB members)",
      "Bibliotecas universitarias en adquisiciones extraordinarias",
      "Coleccionistas privados de libros raros y manuscritos",
      "Fondos de inversión en libros históricos como activos"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Librerías de libro antiguo de máximo nivel (ILAB members)",
    "msdSpecs": {
      "paletteNote": "Rare Books, Antiquarian Trade, Bibliophile Collections",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Antiquarian book catalogue, binding swatches,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#8B2020",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "159",
    "code": "EST-159",
    "name": "FORENSIC EVIDENCE DOCUMENTATION",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "Los protocolos de documentación forense — fotografía de evidencia, cadena de custodia, informes de laboratorio forense — como sistema de diseño para documentos donde la irrefutabilidad de la evidencia es el valor central: FOTOGRAFÍA FORENSE DE EVIDENCIA: La fotografía forense sigue protocolos estrictos: → Escala de referencia: Regla milimetrada en cada fotografía → Número de item: Etiqueta numerada junto a cada evidencia → Condición de iluminación: Luz de laboratorio controlada → Ángulos múltiples: Vista general + vistas de detalle En el documento: Las fotografías de datos/evidencias siguen este protocolo — con su propia escala de referencia visual. CADENA DE CUSTODIA COMO PROVENANCE: → Quién generó el dato: El nombre del analista con firma → Cuándo: Timestamp exacto (fecha, hora, zona horaria) → Dónde: La fuente primaria del dato → Cómo: El método de recolección/análisis → Quién lo ha tenido desde entonces: La cadena de revisores",
    "niches": [
      "Laboratorios forenses y despachos de peritos judiciales",
      "Bufetes de abogados en litigación de alta cuantía",
      "Auditoras en detección de fraude y forensic accounting",
      "Agencias reguladoras en documentación de sanciones"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Laboratorios forenses y despachos de peritos judiciales",
    "msdSpecs": {
      "paletteNote": "Evidence/Custody",
      "typographyNote": "Fraunces (Display) + DM Sans (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Chain of custody forms, evidence markers,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#003087",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "160",
    "code": "EST-160",
    "name": "GRAND PRIX RACING TELEMETRY",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€2,997   |  Precio Sistema Bundle: €8,997 · Bundle €8,997",
    "minPriceEur": 2997,
    "prompt": "La telemetría de un monoplaza de Fórmula 1 y la suite de herramientas de análisis de datos que usan los ingenieros de carrera como sistema de diseño para documentos de análisis en tiempo real de máxima sofisticación: MAPA DE PISTA CON OVERLAY DE TELEMETRÍA: El trazado de la pista (Monaco, Silverstone, Spa) con capas de telemetría superpuestas como layout de análisis: → Trazo de la pista: Línea base del análisis → Overlay de velocidad: Gradiente rojo→verde sobre la pista → Overlay de aceleración: Los puntos de máxima fuerza G → Overlay de frenada: Las zonas de máxima desaceleración → Overlay de dirección: El ángulo del volante en cada punto CANALES DE TELEMETRÍA COMO TRACKS: Los canales de datos de F1 como sistema de visualización: → Canal 1 — Velocidad (km/h): La velocidad del proyecto → Canal 2 — RPM: Las rotaciones del equipo → Canal 3 — Temperatura de neumáticos: El desgaste de recursos → Canal 4 — DRS activado: Las ventajas competitivas activas → Canal 5 — G lateral: La presión en las curvas del mercado → Canal 6 — Throttle position: La apertura del gas estratégico → Canal 7 — Brake pressure: La capacidad de frenada en crisis",
    "niches": [
      "Equipos de Fórmula 1 y deportes de motor de élite",
      "Fabricantes de automóviles deportivos de alta gama",
      "Consultoras de analítica de datos en tiempo real",
      "Organizaciones deportivas de alto rendimiento en análisis data"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Equipos de Fórmula 1 y deportes de motor de élite",
    "msdSpecs": {
      "paletteNote": "Formula 1, Motorsport Telemetry, Racing Strategy",
      "typographyNote": "Bricolage Grotesque (Display) + Manrope (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "F1 track maps, speed heatmaps, sector times,",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#1A1A1A",
      "surface": "#1A1A1A",
      "card": "#CC0000",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FF6600",
      "accentSecondary": "#34D399",
      "borderColor": "#FFFFFF",
      "displayFont": "Bricolage Grotesque",
      "bodyFont": "Manrope",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 3,
      "shadowCss": "4px 4px 0px #FF6600",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "brutal"
    }
  },
  {
    "id": "161",
    "code": "EST-161",
    "name": "MASTER CHESS OPENING THEORY COMPENDIUM",
    "collection": "UHT Entrega 3 (137-161)",
    "category": "Ultra High Ticket",
    "commercialRating": 5,
    "exclusivity": "🔐🔐🔐🔐 ABSOLUTA",
    "difficulty": "████████ INSUPERABLE",
    "ticketRange": "€3,497   |  Precio Sistema Bundle: €10,997 · Bundle €10,997",
    "minPriceEur": 3497,
    "prompt": "El arte de la memoria — desde los griegos de Simónides hasta el Teatro de Camillo, desde los palacios mentales de Sherlock Holmes hasta los campeones mundiales de memoria — como sistema de diseño para documentos que organizan el conocimiento en espacio navegable: TEATRO ROMANO COMO ARQUITECTURA DE INFORMACIÓN: El teatro romano (la Cavea, la Orchestra, la Scaena) como layout: → Scaena (escenario): El argumento principal, la acción → Orchestra: El espacio de conexión y síntesis → Cavea ima (primeras filas): Los datos de primer orden → Cavea media: Los datos de segundo orden → Cavea summa (galería): Los datos contextuales → Palcos laterales: Las perspectivas alternativas IMÁGENES MNEMÓNICAS COMO ICONOGRAFÍA: La técnica clásica de la memoria usa imágenes activas, inusuales y emocionales para anclar conceptos en lugares mentales: → Imagen tipo A (Agentes): Figuras humanas en acción extrema representando los conceptos más importantes → Imagen tipo B (Pacientes): Los objetos sobre los que actúan → Acción (Verbum): El verbo que conecta agente y paciente En el documento: Ilustraciones alegóricas de alta densidad que condensan los conceptos centrales en imágenes memorables. LOS SIETE PILARES DE CAMILLO: El teatro de Camillo tenía 7 pilares (los 7 planetas clásicos) con 7 subpalcos cada uno = 49 zonas de conocimiento total. En el documento: 7 secciones principales × 7 subsecciones = estructura de 49 unidades de información perfectamente navegable.",
    "niches": [
      "Campeones y entrenadores de memoria en comunicación personal",
      "Instituciones educativas con métodos de memoria clásicos",
      "Consultoras de conocimiento organizacional y knowledge management",
      "Tecnología educativa basada en espacial learning y VR"
    ],
    "idealProducts": [
      "Brand Kits",
      "Playbooks",
      "Pitch Decks"
    ],
    "buyerProfile": "Campeones y entrenadores de memoria en comunicación personal",
    "msdSpecs": {
      "paletteNote": "Theatre/Gold/Mnem.",
      "typographyNote": "Cormorant Garamond (Display) + Lora (Body) + JetBrains Mono (Tabular)",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Memory palace architecture, 7 pillars, stage",
      "coreComponents": [
        "Hero Tipográfico",
        "Tarjetas Modulares",
        "Tabla Comparativa",
        "Bloque Editorial"
      ]
    },
    "tokens": {
      "bg": "#F5EBD6",
      "surface": "#EADBC0",
      "card": "#FBF5E8",
      "text": "#291D12",
      "mutedText": "#6B523A",
      "accent": "#D4AF37",
      "accentSecondary": "#B4832C",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "S2-01",
    "code": "S2-01",
    "name": "Whisper Luxury™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Lujo tan sutil que solo los conocedores lo reconocen. Diseño donde el lujo se susurra, no se grita. Tipografía ultra fina en peso light, espacios negativos monumentales, detalles casi invisibles que revelan sofisticación solo al observador atento. Paleta de grises cálidos con un único acento en champagne pálido.",
    "niches": [
      "Family offices",
      "wealth management",
      "private banking",
      "colecciones de arte."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Family offices, wealth management, private banking, colecciones de arte.",
    "msdSpecs": {
      "paletteNote": "#090807 / #D4AF37 / #FBF8F1",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tipografía: Peso 300 (Light) exclusivamente Tracking: +50 a +100 (muy abierto) Márgenes: 15-20% del canvas Color: Grises cálidos (warm grays) + champagne #F7E7CE Líneas: 0.25px máximo (casi invisibles) Fotografía: Desaturada al 70%, contraste bajo Textura: Ninguna (pureza absoluta)",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "S2-02",
    "code": "S2-02",
    "name": "Tectonic Calm™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Estabilidad geológica como metáfora visual. Capas horizontales sutiles que evocan estratos geológicos. Sensación de profundidad temporal y estabilidad milenaria. Composición horizontal dominante con bandas de color tierra ultra refinadas.",
    "niches": [
      "Fondos soberanos",
      "infraestructura",
      "real estate institucional",
      "legados familiares."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Fondos soberanos, infraestructura, real estate institucional, legados familiares.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Estructura: Bandas horizontales de 60-80px Paleta: Estratos de grises, beige, piedra, carbón Tipografía: Sans serif condensada, alineación izquierda Transiciones: Gradientes de 2-3% entre bandas Fotografía: Integrada como \"estrato\" más Gráficos: Líneas horizontales predominantes Sensación: Antigüedad, permanencia, confianza absoluta",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-03",
    "code": "S2-03",
    "name": "Vapor Precision™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Precisión que parece evaporarse en elegancia. Elementos que flotan con ligereza extrema pero están posicionados con exactitud milimétrica. Sensación de que el diseño respira, pero cada elemento está matemáticamente calculado.",
    "niches": [
      "Venture capital",
      "tech M&A",
      "innovation labs."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Venture capital, tech M&A, innovation labs.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Outfit + Plus Jakarta Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Espaciado: Sistema de 8px con multiplicadores de 1.618 (φ) Elementos: Parecen flotar (sin bordes visibles) Sombras: Solo ambient occlusion sutil (0, 4px, 24px, rgba 0.03) Color: Monocromático con variaciones de 5% en luminosidad Tipografía: Variable font con peso dinámico sutil Sensación: Ligereza controlada, precisión invisible",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Plus Jakarta Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 16,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 32px rgba(0, 0, 0, 0.22)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "glass"
    }
  },
  {
    "id": "S2-04",
    "code": "S2-04",
    "name": "Onyx Intelligence™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Negro absoluto como símbolo de conocimiento profundo. Negro ónix puro como canvas. Elementos emergen como revelaciones. Tipografía en blanco puro con tracking amplio. Cada palabra pesa. Diagramas en líneas blancas ultra finas como constelaciones de conocimiento.",
    "niches": [
      "Think tanks",
      "estrategia geopolítica",
      "advisory de alto nivel",
      "inteligencia de mercados."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Think tanks, estrategia geopolítica, advisory de alto nivel, inteligencia de mercados.",
    "msdSpecs": {
      "paletteNote": "#0A0A0A / #FFFFFF / #F8FAFC",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fondo: #0A0A0A (negro profundo, no absoluto) Texto: #FFFFFF puro, peso 400-500 Tracking: +80 en títulos Diagramas: Líneas de 0.5px en blanco 80% Acentos: Solo líneas, nunca fills de color Fotografía: Alto contraste, viñeteado profundo Sensación: Profundidad intelectual, misterio controlado",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#0A0A0A",
      "surface": "#0A0A0A",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FFFFFF",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-05",
    "code": "S2-05",
    "name": "Porcelain Editorial™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Fragilidad aparente con estructura impecable. Estética de porcelana fina: blanco cremoso con venas sutiles de color. Tipografía serif delicada pero perfectamente legible. Layouts que parecen frágiles pero tienen estructura editorial robusta.",
    "niches": [
      "Galerías de arte",
      "subastas",
      "marcas heritage",
      "hospitality de lujo."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Galerías de arte, subastas, marcas heritage, hospitality de lujo.",
    "msdSpecs": {
      "paletteNote": "#FDFBF7 / #ACE1D4 / #111318",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fondo: #FDFBF7 (blanco porcelana cálido) Venas: Líneas orgánicas sutiles en #E8E4DC Tipografía: Serif con contraste medio (Cormorant, Freight) Color acento: Azul celadón #ACE1D4 o rosa pálido #F5E6E8 Bordes: Ninguno (elementos flotan) Sombras: Difusas, color tinted (no grises) Sensación: Refinamiento artesanal, coleccionable",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FDFBF7",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#ACE1D4",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "S2-06",
    "code": "S2-06",
    "name": "Zero Interface™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "La interfaz más avanzada es la que desaparece. Diseño tan limpio que parece no tener diseño. Contenido puro sin adornos. La sofisticación está en la ausencia total de elementos decorativos. Solo tipografía, espacio y datos.",
    "niches": [
      "AI companies",
      "deep tech",
      "research institutions",
      "academic papers premium."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "AI companies, deep tech, research institutions, academic papers premium.",
    "msdSpecs": {
      "paletteNote": "#FFFFFF / #DC2626 / #09090B",
      "typographyNote": "Fraunces + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Decoración: Cero (literalmente ningún elemento decorativo) Separadores: Solo espacio en blanco Tipografía: Una sola familia, máximo 3 pesos Color: Negro + un gris + blanco (3 valores máximo) Gráficos: Solo cuando son datos, nunca decorativos Bordes: Ninguno en ningún elemento Sensación: Post-diseño, confianza absoluta en el contenido",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F4F4F5",
      "card": "#FAFAFA",
      "text": "#09090B",
      "mutedText": "#52525B",
      "accent": "#DC2626",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "S2-07",
    "code": "S2-07",
    "name": "Magnetic Field™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Elementos que parecen atraerse y repelerse con precisión física. Composición donde los elementos parecen posicionados por fuerzas magnéticas invisibles. Tensión visual controlada. Espacios que 'empujan' y elementos que 'atraen'. Física visual como principio de diseño.",
    "niches": [
      "Physics-based tech",
      "energy sector",
      "aerospace",
      "quantum computing."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Physics-based tech, energy sector, aerospace, quantum computing.",
    "msdSpecs": {
      "paletteNote": "#020B14 / #06B6D4 / #ECFEFF",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Layout: Asimétrico pero balanceado por \"peso visual\" Espaciado: Variable según \"densidad\" de contenido Líneas de campo: Curvas sutiles conectando elementos Color: Gradientes radiales muy sutiles (campo magnético) Tipografía: Pesos variables según proximidad al \"centro\" Sensación: Dinamismo controlado, energía contenida",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #06B6D433",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "S2-08",
    "code": "S2-08",
    "name": "Terminal Luxe™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Estética de terminal de comandos elevada a lujo. Monospace premium sobre fondo oscuro. Estética hacker pero refinada. Comandos como poesía visual. La crudeza técnica transformada en sofisticación extrema.",
    "niches": [
      "Cybersecurity",
      "developer tools enterprise",
      "infrastructure",
      "DevOps platforms."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Cybersecurity, developer tools enterprise, infrastructure, DevOps platforms.",
    "msdSpecs": {
      "paletteNote": "#1A1A2E / #FFB627 / #F8FAFC",
      "typographyNote": "Archivo + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tipografía: Monospace premium (Berkeley Mono, MonoLisa, Dank Mono) Fondo: #1A1A2E (azul-negro profundo) Texto: #E0E0E0 (no blanco puro, menos fatiga) Acentos: Verde terminal #4AF626 o ámbar #FFB627 Cursor: Bloque parpadeante simulado Numeración: Líneas numeradas como código Sensación: Poder técnico, acceso privilegiado",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#1A1A2E",
      "surface": "#1A1A2E",
      "card": "#14171F",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#FFB627",
      "accentSecondary": "#00FFFF",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Archivo",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 4,
      "borderWidthPx": 1,
      "shadowCss": "0 0 24px #FFB62733",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "neon"
    }
  },
  {
    "id": "S2-09",
    "code": "S2-09",
    "name": "Liquid Mercury™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Fluidez metálica contenida en estructura. Gradientes metálicos líquidos contenidos en formas geométricas precisas. Mercurio digital que fluye pero nunca se derrama. Sofisticación tecnológica con materialidad tangible.",
    "niches": [
      "Fintech premium",
      "trading platforms",
      "wealth tech",
      "crypto institutional."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Fintech premium, trading platforms, wealth tech, crypto institutional.",
    "msdSpecs": {
      "paletteNote": "#0A0E17 / #38BDF8 / #F8FAFC",
      "typographyNote": "Manrope + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Gradientes: Metálicos (plata, mercurio, titanio) Dirección: Siempre diagonal 135° o 315° Contenedores: Bordes perfectos, esquinas variables Reflejos: Highlights sutiles en esquinas superiores Fondo: Negro o gris muy oscuro para contraste Tipografía: Sans serif con peso medio, kern ajustado Sensación: Tecnología premium, innovación material",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#0A0E17",
      "surface": "#111827",
      "card": "#1E293B",
      "text": "#F8FAFC",
      "mutedText": "#94A3B8",
      "accent": "#38BDF8",
      "accentSecondary": "#818CF8",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "S2-10",
    "code": "S2-10",
    "name": "Stealth Geometry™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Geometría de avión stealth aplicada a diseño. Ángulos facetados como superficies de radar. Formas que desvían la atención hacia donde debe ir. Geometría agresiva pero contenida. Poder militar transformado en sofisticación corporativa.",
    "niches": [
      "Defense contractors",
      "aerospace",
      "government consulting",
      "security firms."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Defense contractors, aerospace, government consulting, security firms.",
    "msdSpecs": {
      "paletteNote": "#020B14 / #06B6D4 / #ECFEFF",
      "typographyNote": "Manrope + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Ángulos: Predominantemente 23°, 45°, 67° (no 90°) Superficies: Planas con transiciones angulares Color: Grises con matiz azul (stealth gray) Líneas: Precisas, nunca curvas Sombras: Direccionales, consistentes con \"fuente de luz\" Tipografía: Condensada, angular si es posible Sensación: Precisión militar, tecnología avanzada",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Manrope",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 6,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "metallic"
    }
  },
  {
    "id": "S2-11",
    "code": "S2-11",
    "name": "Senate Modern™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Autoridad gubernamental modernizada sin perder peso. Estética de documento oficial reinterpretada. Sellos abstractos, numeración formal, márgenes institucionales. Poder del estado transformado en elegancia corporativa.",
    "niches": [
      "Government affairs",
      "policy documents",
      "regulatory compliance",
      "international organizations."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Government affairs, policy documents, regulatory compliance, international organizations.",
    "msdSpecs": {
      "paletteNote": "#07162B / #1A365D / #F0F7FF",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Márgenes: 25mm mínimo (estándar oficial) Numeración: Esquinas con formato de acta Sellos: Círculos abstractos con líneas finas Tipografía: Serif institucional (Charter, Georgia Pro) Color: Navy #1A365D + gold muted #C9A227 Headers: Centrados con líneas decorativas mínimas Sensación: Oficialidad, legitimidad, peso histórico",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#07162B",
      "surface": "#0B213F",
      "card": "#0F2B52",
      "text": "#F0F7FF",
      "mutedText": "#93C5FD",
      "accent": "#1A365D",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "S2-12",
    "code": "S2-12",
    "name": "Archive Index™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Sistema de archivo elevado a arte visual. Estética de archivo histórico premium. Numeración de referencia, sistemas de clasificación visibles, jerarquía de carpetas y secciones. La organización como forma de belleza.",
    "niches": [
      "Due diligence reports",
      "legal discovery",
      "research compilations",
      "knowledge bases."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Due diligence reports, legal discovery, research compilations, knowledge bases.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Numeración: Sistema visible (1.2.3.4 formato) Tabs: Indicadores de sección en márgenes Tipografía: Mix de sans (números) y serif (texto) Color: Papel envejecido digital #F4F1EA Líneas: Pautado sutil visible Referencias cruzadas: Números en círculos Sensación: Organización perfecta, acceso sistemático",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-13",
    "code": "S2-13",
    "name": "Foundation Stone™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Solidez de piedra angular institucional. Peso visual de piedra. Tipografía que parece grabada. Colores de materiales naturales nobles. Sensación de permanencia centenaria desde el primer vistazo.",
    "niches": [
      "Endowments",
      "foundations",
      "legacy planning",
      "institutional mandates."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Endowments, foundations, legacy planning, institutional mandates.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #8B8680 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tipografía: Serif con serifas pronunciadas, peso bold Tracking: Ligeramente condensado para densidad Color: Piedra #8B8680, carbón #36454F, crema #FFFDD0 Texturas: Piedra pulida sutil (muy sutil) Composición: Simétrica, centrada, monumental Espaciado: Generoso pero no excesivo Sensación: Fundacional, permanente, incuestionable",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#8B8680",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-14",
    "code": "S2-14",
    "name": "Meridian Precision™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Precisión cartográfica como lenguaje de autoridad. Estética de mapas de navegación premium. Líneas de meridianos, coordenadas, precisión geográfica transformada en precisión de negocio. Rosa de los vientos abstracta.",
    "niches": [
      "Global strategy",
      "international expansion",
      "logistics",
      "geopolitical consulting."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Global strategy, international expansion, logistics, geopolitical consulting.",
    "msdSpecs": {
      "paletteNote": "#07162B / #38BDF8 / #F0F7FF",
      "typographyNote": "Barlow Condensed + Public Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Líneas: Muy finas, tipo cartografía (0.5px) Grids: Visibles pero sutiles, como latitud/longitud Numeración: Coordenadas en esquinas Tipografía: Sans condensada para labels Color: Navy profundo + crema cartográfico Iconografía: Símbolos cartográficos abstractos Sensación: Navegación, dirección, precisión global",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#07162B",
      "surface": "#0B213F",
      "card": "#0F2B52",
      "text": "#F0F7FF",
      "mutedText": "#93C5FD",
      "accent": "#38BDF8",
      "accentSecondary": "#FBBF24",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Barlow Condensed",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "blueprint"
    }
  },
  {
    "id": "S2-15",
    "code": "S2-15",
    "name": "Constitutional Modern™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Documento fundacional reinterpretado. Gravitas de documento constitucional con tipografía contemporánea. Preámbulos visuales, artículos numerados, estructura de ley transformada en diseño premium.",
    "niches": [
      "Corporate governance",
      "partnership agreements",
      "founding documents",
      "bylaws."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Corporate governance, partnership agreements, founding documents, bylaws.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Estructura: Artículos y secciones claramente numerados Tipografía: Serif moderna para cuerpo, sans para números Capitulares: Primera letra destacada elegantemente Color: Negro + pergamino moderno Márgenes: Generosos con notas al margen opcionales Firmas: Espacio para signatarios con líneas Sensación: Fundacional, vinculante, histórico",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-16",
    "code": "S2-16",
    "name": "Theorem Canvas™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Matemáticas puras como forma estética. Estética de demostración matemática elegante. Espacios para teoremas, corolarios, pruebas. La lógica como belleza visual. Notación precisa, estructura de argumento.",
    "niches": [
      "Quantitative research",
      "algorithmic strategies",
      "academic consulting",
      "R&D reports."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Quantitative research, algorithmic strategies, academic consulting, R&D reports.",
    "msdSpecs": {
      "paletteNote": "#FFFBEB / #F97316 / #09090B",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Estructura: QED format (proposición → prueba → conclusión) Tipografía: Serif matemática (STIX, Latin Modern) Símbolos: Integrados elegantemente con texto Numeración: Teorema 1.1, Lema 1.2, etc. Cajas: Recuadros para definiciones y teoremas Color: Mínimo (negro + un acento para énfasis) Sensación: Rigor intelectual, verdad demostrable",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FFFBEB",
      "surface": "#FEF3C7",
      "card": "#FFFFFF",
      "text": "#09090B",
      "mutedText": "#3F3F46",
      "accent": "#F97316",
      "accentSecondary": "#2563EB",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-17",
    "code": "S2-17",
    "name": "Dialectic Structure™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Tesis-antítesis-síntesis como sistema visual. Diseño que visualiza argumentación dialéctica. Dos columnas en tensión que convergen. Contraposición visual resuelta en síntesis. Filosofía como arquitectura.",
    "niches": [
      "Strategic frameworks",
      "comparative analysis",
      "M&A rationale",
      "investment thesis."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Strategic frameworks, comparative analysis, M&A rationale, investment thesis.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Layout: Dos columnas que convergen hacia abajo Color: Dos tonos en tensión (ej: azul frío vs. terracota) Tipografía: Pesos contrastados para tesis/antítesis Síntesis: Elemento central unificador Líneas: Conectoras que muestran relaciones Flechas: Abstractas, elegantes, direccionales Sensación: Pensamiento profundo, resolución intelectual",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-18",
    "code": "S2-18",
    "name": "Index Intellectus™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Índice académico como obra maestra visual. La belleza de un índice perfectamente organizado. Jerarquías múltiples visibles, cross-references elegantes, sistema de navegación como arte. Conocimiento cartografiado.",
    "niches": [
      "Comprehensive reports",
      "research compendiums",
      "methodology manuals."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Comprehensive reports, research compendiums, methodology manuals.",
    "msdSpecs": {
      "paletteNote": "#020B14 / #06B6D4 / #ECFEFF",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Jerarquías: 4-5 niveles con indentación precisa Numeración: Multinivel (1.2.3.4) consistente Referencias: Página en alineación derecha perfecta Tipografía: Monospace para números, serif para texto Líneas guía: Puntos o líneas finas conectando Agrupación: Espaciado que agrupa secciones relacionadas Sensación: Organización suprema, acceso total al conocimiento",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#020B14",
      "surface": "#061829",
      "card": "#0B243B",
      "text": "#ECFEFF",
      "mutedText": "#67E8F9",
      "accent": "#06B6D4",
      "accentSecondary": "#34D399",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-19",
    "code": "S2-19",
    "name": "Codex Premium™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Manuscrito medieval digitalizado con precisión contemporánea. Estética de códice antiguo con ejecución digital impecable. Iniciales decorativas sutiles, márgenes para anotaciones, estructura de pergamino premium. Sabiduría atemporal.",
    "niches": [
      "Heritage brands",
      "master documents",
      "definitive guides",
      "institutional history."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Heritage brands, master documents, definitive guides, institutional history.",
    "msdSpecs": {
      "paletteNote": "#F5E6D3 / #704214 / #111318",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Tipografía: Serif con influencia humanista Iniciales: Primera letra de sección elaborada Márgenes: Amplios con espacio para glosas Color: Tinta sépia #704214 sobre pergamino #F5E6D3 Ornamentos: Líneas decorativas mínimas, abstractas Numeración: Folios (f. 1r, 1v) opcional Sensación: Conocimiento ancestral, transmisión de sabiduría",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#F5E6D3",
      "surface": "#F3F2EE",
      "card": "#FFFFFF",
      "text": "#111318",
      "mutedText": "#52525B",
      "accent": "#704214",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "monastic"
    }
  },
  {
    "id": "S2-20",
    "code": "S2-20",
    "name": "Axiom Grid™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Verdades fundamentales organizadas geométricamente. Cada elemento es un axioma visual inamovible. Grid ultra estricto donde nada puede moverse ni un píxel. La verdad no se negocia, tampoco el diseño.",
    "niches": [
      "Scientific presentations",
      "data governance",
      "regulatory frameworks."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Scientific presentations, data governance, regulatory frameworks.",
    "msdSpecs": {
      "paletteNote": "#FFFFFF / #DC2626 / #09090B",
      "typographyNote": "Outfit + Public Sans",
      "gridNote": "12 columnas · baseline 8px · gutter 24px",
      "effectsNote": "Grid: Matemáticamente perfecto, visible en estructura Elementos: Snap estricto, sin excepciones Espaciado: Sistema de 4px multiplicado consistentemente Color: Monocromático, sin gradientes Tipografía: Pesos exactos (400, 500, 700, nunca intermedios) Alineación: Perfecta en todos los ejes Sensación: Verdad irrefutable, precisión absoluta",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FFFFFF",
      "surface": "#F4F4F5",
      "card": "#FAFAFA",
      "text": "#09090B",
      "mutedText": "#52525B",
      "accent": "#DC2626",
      "accentSecondary": "#18181B",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Outfit",
      "bodyFont": "Public Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 0,
      "borderWidthPx": 2,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "12 columnas · baseline 8px · gutter 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "geometric"
    }
  },
  {
    "id": "S2-21",
    "code": "S2-21",
    "name": "Horizon Command™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Vista desde la cima del control estratégico. Perspectiva de quien ve todo el horizonte. Composición con punto de fuga elevado. Sensación de visión panorámica y control total. Liderazgo visual.",
    "niches": [
      "CEO presentations",
      "vision documents",
      "strategic roadmaps",
      "board decks."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "CEO presentations, vision documents, strategic roadmaps, board decks.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Composición: Punto de fuga alto, vista desde arriba Líneas: Convergen hacia el horizonte Espacio: Amplitud que sugiere dominio territorial Color: Azules profundos + amanecer sutil Tipografía: Grande, confiada, espaciada Iconografía: Minimal, solo cuando es esencial Sensación: Visión estratégica, dominio, claridad de futuro",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-22",
    "code": "S2-22",
    "name": "Apex Construct™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Arquitectura de poder corporativo. Construcción visual que asciende. Estructuras que se elevan. Jerarquía que culmina en un punto. Pirámide de poder visualizada con elegancia arquitectónica.",
    "niches": [
      "Organizational structures",
      "growth narratives",
      "investment progression."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Organizational structures, growth narratives, investment progression.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Estructura: Triangular/piramidal ascendente Líneas: Convergentes hacia arriba Peso visual: Mayor en base, refinándose hacia arriba Color: Gradiente de oscuro (base) a claro (cima) Tipografía: Escala descendente con altura Composición: Centrada, monumental Sensación: Ascenso, logro, cúspide del éxito",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  },
  {
    "id": "S2-23",
    "code": "S2-23",
    "name": "Sovereign White™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "El blanco como territorio de poder absoluto. Blanco que no es vacío sino territorio. Cada elemento es una declaración de soberanía sobre ese espacio. Minimalismo como manifestación de poder, no de limitación.",
    "niches": [
      "Luxury real estate",
      "art collections",
      "private aviation",
      "ultra-premium services."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Luxury real estate, art collections, private aviation, ultra-premium services.",
    "msdSpecs": {
      "paletteNote": "#090807 / #D4AF37 / #FBF8F1",
      "typographyNote": "Cormorant Garamond + Lora",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Fondo: Blanco absoluto #FFFFFF Elementos: Negro puro, posicionados con intención Espacio: 70%+ blanco en cada página Tipografía: Bold condensada para títulos Escala: Contrastes extremos (muy grande vs. muy pequeño) Márgenes: Variables pero siempre generosos Sensación: Control total, espacio como poder",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#090807",
      "surface": "#141210",
      "card": "#1C1815",
      "text": "#FBF8F1",
      "mutedText": "#B8A99A",
      "accent": "#D4AF37",
      "accentSecondary": "#8B0000",
      "borderColor": "rgba(255, 255, 255, 0.14)",
      "displayFont": "Cormorant Garamond",
      "bodyFont": "Lora",
      "monoFont": "JetBrains Mono",
      "radiusPx": 2,
      "borderWidthPx": 1,
      "shadowCss": "0 8px 24px rgba(0, 0, 0, 0.35)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": true,
      "effectStyle": "editorial"
    }
  },
  {
    "id": "S2-24",
    "code": "S2-24",
    "name": "Infinite Grid™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "Grid que sugiere expansión ilimitada. Sistema de grid que continúa más allá de los bordes visibles. Sensación de que lo mostrado es solo una ventana a algo mucho más grande. Escala infinita.",
    "niches": [
      "Platform companies",
      "ecosystem plays",
      "global expansion strategies."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Platform companies, ecosystem plays, global expansion strategies.",
    "msdSpecs": {
      "paletteNote": "#F4F1EA / #3F6212 / #232B23",
      "typographyNote": "Fraunces + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Grid: Visible, extendiéndose hasta los bordes Elementos: Algunos cortados por el borde (sugieren continuidad) Escala: Elementos de diferentes tamaños Numeración: Sugiere sistema mayor (página 1 de ∞) Color: Monocromático para no distraer de la estructura Bordes: Los elementos pueden \"salir\" del canvas Sensación: Escala infinita, potencial ilimitado",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#F4F1EA",
      "surface": "#EAE4D7",
      "card": "#FCFBF7",
      "text": "#232B23",
      "mutedText": "#5E685B",
      "accent": "#3F6212",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Fraunces",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 14,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "organic"
    }
  },
  {
    "id": "S2-25",
    "code": "S2-25",
    "name": "Chronos Authority™",
    "collection": "Serie II Propietaria",
    "category": "Propiedad Intelectual Serie II",
    "commercialRating": 5,
    "exclusivity": "Absoluta (Serie II™)",
    "difficulty": "Insuperable",
    "ticketRange": "€3,497-€11,997",
    "minPriceEur": 3497,
    "prompt": "El tiempo como recurso y símbolo de poder. Diseño que comunica dominio sobre el tiempo. Líneas temporales refinadas, hitos monumentales, progresión inevitable hacia el futuro. El tiempo como aliado, no como limitación.",
    "niches": [
      "Multi-year strategies",
      "legacy planning",
      "generational wealth",
      "centennial organizations."
    ],
    "idealProducts": [
      "Board Decks",
      "Metodologías Propietarias",
      "Wealth Reports"
    ],
    "buyerProfile": "Multi-year strategies, legacy planning, generational wealth, centennial organizations.",
    "msdSpecs": {
      "paletteNote": "#FAF8F5 / #1C1917 / #141413",
      "typographyNote": "Plus Jakarta Sans + DM Sans",
      "gridNote": "Rejilla modular adaptable · padding 24px",
      "effectsNote": "Timelines: Horizontales, elegantes, con hitos claros Fechas: Tipografía destacada, formato consistente Progresión: De izquierda a derecha, de oscuro a claro Hitos: Círculos o diamantes con escala variable Líneas conectoras: Finas, precisas, continuas Color: Gradiente temporal (pasado oscuro → futuro brillante) Sensación: Control del tiempo, visión a largo plazo",
      "coreComponents": [
        "Portada Institucional",
        "Arquitectura Modular",
        "Ficha Ejecutiva"
      ]
    },
    "tokens": {
      "bg": "#FAF8F5",
      "surface": "#F2EEE7",
      "card": "#FFFFFF",
      "text": "#141413",
      "mutedText": "#5C5852",
      "accent": "#1C1917",
      "accentSecondary": "#B45309",
      "borderColor": "rgba(15, 23, 42, 0.12)",
      "displayFont": "Plus Jakarta Sans",
      "bodyFont": "DM Sans",
      "monoFont": "JetBrains Mono",
      "radiusPx": 8,
      "borderWidthPx": 1,
      "shadowCss": "0 4px 20px rgba(15, 23, 42, 0.06)",
      "gridSpec": "Rejilla modular adaptable · padding 24px",
      "spacingScale": "4px / 8px / 16px / 24px / 48px",
      "isDark": false,
      "effectStyle": "flat"
    }
  }
];
