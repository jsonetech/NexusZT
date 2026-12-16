//! SDK snippet exporter.
//!
//! Ports `GrowthService.buildSdkSnippet` from `growth-service.ts` for all
//! eight platforms. The code templates are the TypeScript template literals
//! byte-for-byte; `render` substitutes the placeholders that the original
//! `${...}` interpolations produced. `origin` replaces the browser-derived
//! `getOriginUrl()`, so this module never touches `window`.

use crate::model::SdkPlatformId;

use super::utm::encode_uri_component;

/// One generated SDK snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdkSnippet {
    /// Human title of the platform.
    pub title: String,
    /// Suggested file name.
    pub filename: String,
    /// Language identifier used by the UI.
    pub language: String,
    /// One-paragraph summary.
    pub summary: String,
    /// Generated code.
    pub code: String,
}

/// Builds the SDK snippet of `platform` for a site and product.
///
/// `origin` is the public origin of the Atelier server, for example
/// `https://studio.atelier.app`.
pub fn build_sdk_snippet(
    platform: SdkPlatformId,
    site_id: &str,
    product_title: &str,
    origin: &str,
) -> SdkSnippet {
    let collect_url = format!("{origin}/api/growth/collect");
    let tracker_url = format!(
        "{origin}/api/growth/tracker.js?siteId={}",
        encode_uri_component(site_id)
    );
    let tracker_tag = format!("<script async src=\"{tracker_url}\"></script>");

    match platform {
        SdkPlatformId::JsClient => SdkSnippet {
            title: "Cliente JavaScript Ligero + Eventos Declarativos".to_string(),
            filename: format!("atelier-growth-{site_id}.html"),
            language: "html".to_string(),
            summary: "Pega este script antes de </head>. Registra vistas, parámetros UTM, errores JS y botones con atributo data-atelier-event.".to_string(),
            code: render(
                JS_CLIENT_CODE,
                &[
                    ("__PRODUCT_TITLE__", product_title),
                    ("__TRACKER_URL__", &tracker_url),
                ],
            ),
        },
        SdkPlatformId::NodeSdk => SdkSnippet {
            title: "Node.js / Express Server-Side SDK".to_string(),
            filename: "atelier-growth-node.mjs".to_string(),
            language: "javascript".to_string(),
            summary: "Envía hitos de pago, suscripción o webhooks desde tu backend Node sin verse afectado por bloqueadores de anuncios.".to_string(),
            code: render(
                NODE_SDK_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::PhpSdk => SdkSnippet {
            title: "PHP 8+ Server-Side SDK (WordPress / Laravel)".to_string(),
            filename: "AtelierGrowthClient.php".to_string(),
            language: "php".to_string(),
            summary: "Clase PHP lista para registrar eventos de servidor, webhooks de WooCommerce o errores HTTP desde backend.".to_string(),
            code: render(
                PHP_SDK_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::AspNetCore => SdkSnippet {
            title: "ASP.NET Core SDK (C# / IHttpClientFactory)".to_string(),
            filename: "AtelierGrowthService.cs".to_string(),
            language: "csharp".to_string(),
            summary: "Servicio tipado para ASP.NET Core 8+ compatible con inyección de dependencias y registro automático de errores.".to_string(),
            code: render(
                ASP_NET_CORE_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::AspNetFramework => SdkSnippet {
            title: "ASP.NET Framework (.NET 4.x / C#)".to_string(),
            filename: "AtelierGrowthLegacy.cs".to_string(),
            language: "csharp".to_string(),
            summary: "Helper estático compatible con aplicaciones ASP.NET MVC y WebForms existentes.".to_string(),
            code: render(
                ASP_NET_FRAMEWORK_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::IosSwift => SdkSnippet {
            title: "iOS SDK Nativo (Swift / SwiftUI)".to_string(),
            filename: "AtelierGrowth.swift".to_string(),
            language: "swift".to_string(),
            summary: "Cliente async/await en Swift puro para apps iOS que registra pantallas vistas, compras In-App y acciones clave.".to_string(),
            code: render(
                IOS_SWIFT_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::AndroidKotlin => SdkSnippet {
            title: "Android SDK Nativo (Kotlin / Coroutines)".to_string(),
            filename: "AtelierGrowth.kt".to_string(),
            language: "kotlin".to_string(),
            summary: "Objeto Kotlin ligero sin librerías pesadas para registrar descargas, pantallas y conversiones móviles.".to_string(),
            code: render(
                ANDROID_KOTLIN_CODE,
                &[("__COLLECT_URL__", &collect_url), ("__SITE_ID__", site_id)],
            ),
        },
        SdkPlatformId::CmsPlugins => SdkSnippet {
            title: "Guías Sin Código para WordPress, Shopify, Webflow y Plataformas de Cursos".to_string(),
            filename: format!("guias-cms-{site_id}.txt"),
            language: "text".to_string(),
            summary: "Instrucciones directas para instalar el script de Atelier Growth sin editar código fuente en los CMS más usados por creadores.".to_string(),
            code: render(CMS_PLUGINS_CODE, &[("__TRACKER_TAG__", &tracker_tag)]),
        },
    }
}

/// Replaces every placeholder with its value.
///
/// Placeholders are distinctive tokens (`__NAME__`) so they never collide with
/// the braces of the embedded code templates.
fn render(template: &str, replacements: &[(&str, &str)]) -> String {
    let mut rendered = template.to_string();
    for (placeholder, value) in replacements {
        rendered = rendered.replace(placeholder, value);
    }
    rendered
}

// The templates below keep the TypeScript literal byte-for-byte: same lines,
// same indentation, same Spanish copy. Only the `${...}` interpolations became
// `__PLACEHOLDER__` tokens.

const JS_CLIENT_CODE: &str = r##"<!-- 1. Inserción asíncrona sin dependencias (__PRODUCT_TITLE__) -->
<script async src="__TRACKER_URL__"></script>

<!-- 2. Marcado declarativo en botones CTA (cero código extra) -->
<a href="/checkout" data-atelier-event="checkout_start">Comprar ahora</a>
<button type="button" data-atelier-event="lead_download">Descargar guía</button>

<!-- 3. Eventos programáticos opcionales -->
<script>
  window.AtelierGrowth?.track('purchase', {
    path: '/gracias',
    utmCampaign: 'lanzamiento_principal'
  });
</script>"##;

const NODE_SDK_CODE: &str = r##"// Mínimo Node 18+ (fetch nativo, sin dependencias)
const ATELIER_ENDPOINT = '__COLLECT_URL__';
const SITE_ID = '__SITE_ID__';

export async function trackServerEvent(eventName, meta = {}) {
  const res = await fetch(ATELIER_ENDPOINT, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      siteId: SITE_ID,
      eventName,
      path: meta.path || '/api/webhook',
      utmSource: meta.utmSource || '',
      utmMedium: meta.utmMedium || '',
      utmCampaign: meta.utmCampaign || '',
      statusCode: meta.statusCode,
      errorMessage: meta.errorMessage,
    }),
  });
  return res.ok;
}

// Ejemplo al confirmar un pago Stripe / LemonSqueezy:
await trackServerEvent('purchase', {
  path: '/checkout/webhook',
  utmSource: 'newsletter',
  utmMedium: 'email',
  utmCampaign: 'lanzamiento_pro',
});"##;

const PHP_SDK_CODE: &str = r##"<?php
final class AtelierGrowthClient {
  private string $endpoint = '__COLLECT_URL__';
  private string $siteId = '__SITE_ID__';

  public function sendEvent(string $eventName, array $meta = []): bool {
    $payload = json_encode(array_merge([
      'siteId' => $this->siteId,
      'eventName' => $eventName,
      'path' => $_SERVER['REQUEST_URI'] ?? '/',
      'locale' => 'es',
    ], $meta));

    $ch = curl_init($this->endpoint);
    curl_setopt_array($ch, [
      CURLOPT_POST => true,
      CURLOPT_RETURNTRANSFER => true,
      CURLOPT_TIMEOUT => 3,
      CURLOPT_HTTPHEADER => ['Content-Type: application/json'],
      CURLOPT_POSTFIELDS => $payload,
    ]);
    curl_exec($ch);
    $status = curl_getinfo($ch, CURLINFO_HTTP_CODE);
    curl_close($ch);
    return $status >= 200 && $status < 300;
  }
}

// Uso:
$growth = new AtelierGrowthClient();
$growth->sendEvent('purchase', ['utmSource' => 'instagram', 'utmCampaign' => 'lanzamiento']);"##;

const ASP_NET_CORE_CODE: &str = r##"using System.Net.Http.Json;

public sealed class AtelierGrowthService(HttpClient http)
{
    private const string Endpoint = "__COLLECT_URL__";
    private const string SiteId = "__SITE_ID__";

    public async Task TrackAsync(string eventName, string path = "/", string? utmCampaign = null, int? statusCode = null)
    {
        var payload = new
        {
            siteId = SiteId,
            eventName,
            path,
            utmCampaign = utmCampaign ?? string.Empty,
            statusCode
        };
        using var _ = await http.PostAsJsonAsync(Endpoint, payload);
    }
}

// Registro en Program.cs:
// builder.Services.AddHttpClient<AtelierGrowthService>();"##;

const ASP_NET_FRAMEWORK_CODE: &str = r##"using System.Net.Http;
using System.Text;
using System.Threading.Tasks;

public static class AtelierGrowthTracker
{
    private static readonly HttpClient Client = new HttpClient();
    private const string Endpoint = "__COLLECT_URL__";
    private const string SiteId = "__SITE_ID__";

    public static async Task TrackEventAsync(string eventName, string path = "/")
    {
        var json = $"{{\"siteId\":\"{SiteId}\",\"eventName\":\"{eventName}\",\"path\":\"{path}\"}}";
        var content = new StringContent(json, Encoding.UTF8, "application/json");
        await Client.PostAsync(Endpoint, content).ConfigureAwait(false);
    }
}"##;

const IOS_SWIFT_CODE: &str = r##"import Foundation

final class AtelierGrowth {
    static let shared = AtelierGrowth()
    private let endpoint = URL(string: "__COLLECT_URL__")!
    private let siteId = "__SITE_ID__"

    func track(eventName: String, screen: String = "/", campaign: String = "") {
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")

        let body: [String: Any] = [
            "siteId": siteId,
            "eventName": eventName,
            "path": screen,
            "utmCampaign": campaign,
            "deviceHint": "mobile",
            "locale": Locale.current.language.languageCode?.identifier ?? "es"
        ]
        request.httpBody = try? JSONSerialization.data(withJSONObject: body)
        URLSession.shared.dataTask(with: request).resume()
    }
}

// Uso en SwiftUI:
// .onAppear { AtelierGrowth.shared.track(eventName: "page_view", screen: "/curso-modulo-1") }"##;

const ANDROID_KOTLIN_CODE: &str = r##"import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

object AtelierGrowth {
    private const val ENDPOINT = "__COLLECT_URL__"
    private const val SITE_ID = "__SITE_ID__"

    suspend fun track(eventName: String, screen: String = "/", campaign: String = "") = withContext(Dispatchers.IO) {
        val url = URL(ENDPOINT)
        val conn = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            setRequestProperty("Content-Type", "application/json")
            doOutput = true
        }
        val payload = JSONObject().apply {
            put("siteId", SITE_ID)
            put("eventName", eventName)
            put("path", screen)
            put("utmCampaign", campaign)
            put("deviceHint", "mobile")
        }
        conn.outputStream.use { it.write(payload.toString().toByteArray()) }
        conn.responseCode
        conn.disconnect()
    }
}"##;

const CMS_PLUGINS_CODE: &str = r##"SNIPPET ÚNICO PARA TODOS LOS CMS:
__TRACKER_TAG__

1. WORDPRESS (WPCode / Insert Headers and Footers):
   - Instala "WPCode" -> Code Snippets -> Header & Footer.
   - Pega el snippet en "Header" y guarda.
   - En botones Gutenberg añade el atributo data-atelier-event="checkout_start".

2. SHOPIFY:
   - Ve a Tienda Online -> Temas -> Editar código -> layout/theme.liquid.
   - Pega el snippet justo antes de </head> y guarda.

3. WEBFLOW / FRAMER:
   - Project Settings -> Custom Code -> Head Code.
   - Pega el snippet y publica tu dominio.

4. TEACHABLE / KAJABI / HOTMART LANDINGS:
   - Site -> Code Snippets -> Head Code Snippets.
   - Pega el snippet y asigna data-atelier-event="purchase" en tu página de gracias."##;
