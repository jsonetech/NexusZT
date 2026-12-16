//! Unit and golden tests for the growth utilities.
//!
//! The SDK goldens use a fixed site id, product title, and origin, and were
//! transcribed independently from `growth-service.ts`.

use atelier_core::*;

const SITE_ID: &str = "atelier-021-est001";
const PRODUCT_TITLE: &str = "Brand Kit Completo";
const ORIGIN: &str = "https://studio.atelier.app";

fn utm_link(
    label: &str,
    source: &str,
    medium: &str,
    campaign: &str,
    content: &str,
    term: &str,
    full_url: &str,
) -> UtmLinkRecord {
    UtmLinkRecord {
        id: "utm-test".to_string(),
        label: label.to_string(),
        base_url: "https://tusitio.com/kit-digital".to_string(),
        utm_source: source.to_string(),
        utm_medium: medium.to_string(),
        utm_campaign: campaign.to_string(),
        utm_content: content.to_string(),
        utm_term: term.to_string(),
        full_url: full_url.to_string(),
        created_at: "2026-12-16T10:00:00.000Z".to_string(),
    }
}

// ---------------------------------------------------------------------------
// sanitize_external_url
// ---------------------------------------------------------------------------

#[test]
fn sanitize_external_url_keeps_http_and_https() {
    assert_eq!(
        sanitize_external_url("https://example.com/checkout"),
        "https://example.com/checkout"
    );
    assert_eq!(
        sanitize_external_url("http://example.com"),
        "http://example.com"
    );
    // The TypeScript regex is case-insensitive and returns the input as-is.
    assert_eq!(
        sanitize_external_url("HTTP://Example.COM/Path"),
        "HTTP://Example.COM/Path"
    );
}

#[test]
fn sanitize_external_url_falls_back_on_empty_input() {
    assert_eq!(sanitize_external_url(""), DEFAULT_URL_FALLBACK);
    assert_eq!(sanitize_external_url("   "), DEFAULT_URL_FALLBACK);
    assert_eq!(sanitize_external_url("\n\t"), DEFAULT_URL_FALLBACK);
}

#[test]
fn sanitize_external_url_rejects_dangerous_schemes() {
    for raw in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "JAVASCRIPT:alert(1)",
        "data:text/html;base64,PHNjcmlwdD4=",
        "DATA:image/png;base64,AAAA",
        "vbscript:msgbox(1)",
        "VBScript:msgbox(1)",
        "  javascript:alert(1)  ",
    ] {
        assert_eq!(
            sanitize_external_url(raw),
            DEFAULT_URL_FALLBACK,
            "input {raw:?}"
        );
    }
}

#[test]
fn sanitize_external_url_prefixes_protocol_less_input() {
    assert_eq!(
        sanitize_external_url("example.com/path"),
        "https://example.com/path"
    );
    assert_eq!(
        sanitize_external_url("//cdn.example.com/x"),
        "https://cdn.example.com/x"
    );
    assert_eq!(sanitize_external_url("///triple"), "https://triple");
    assert_eq!(sanitize_external_url("/relative"), "https://relative");
    assert_eq!(
        sanitize_external_url(" example.com "),
        "https://example.com"
    );
    // Source quirks preserved: non-http schemes and bare words are prefixed.
    assert_eq!(sanitize_external_url("ftp://x"), "https://ftp://x");
    assert_eq!(sanitize_external_url("javascript"), "https://javascript");
    assert_eq!(sanitize_external_url("data"), "https://data");
}

#[test]
fn sanitize_external_url_accepts_a_custom_fallback() {
    assert_eq!(
        sanitize_external_url_with_fallback("javascript:alert(1)", "https://safe.example"),
        "https://safe.example"
    );
    assert_eq!(
        sanitize_external_url_with_fallback("", "https://safe.example"),
        "https://safe.example"
    );
}

// ---------------------------------------------------------------------------
// build_utm_csv
// ---------------------------------------------------------------------------

#[test]
fn utm_csv_of_no_links_is_only_the_header() {
    assert_eq!(
        build_utm_csv(&[]),
        "Nombre,Source,Medium,Campaign,Content,Term,URL Completa"
    );
}

#[test]
fn utm_csv_quotes_every_cell_and_doubles_inner_quotes() {
    let links = [
        utm_link(
            "Bio de Instagram",
            "instagram",
            "organic_social",
            "lanzamiento_q4",
            "bio_link",
            "",
            "https://tusitio.com/kit-digital?utm_source=instagram",
        ),
        utm_link(
            "Guille \"El\" Pro",
            "news",
            "",
            "",
            "",
            "a,b",
            "https://x.test/?q=\"1\"",
        ),
    ];

    let expected = concat!(
        "Nombre,Source,Medium,Campaign,Content,Term,URL Completa\n",
        "\"Bio de Instagram\",\"instagram\",\"organic_social\",\"lanzamiento_q4\",\"bio_link\",\"\",\"https://tusitio.com/kit-digital?utm_source=instagram\"\n",
        "\"Guille \"\"El\"\" Pro\",\"news\",\"\",\"\",\"\",\"a,b\",\"https://x.test/?q=\"\"1\"\"\""
    );

    assert_eq!(build_utm_csv(&links), expected);
    assert!(!build_utm_csv(&links).ends_with('\n'));
}

// ---------------------------------------------------------------------------
// build_tracker_script_tag
// ---------------------------------------------------------------------------

#[test]
fn tracker_script_tag_uses_the_given_origin() {
    assert_eq!(
        build_tracker_script_tag(SITE_ID, ORIGIN),
        "<script async src=\"https://studio.atelier.app/api/growth/tracker.js?siteId=atelier-021-est001\"></script>"
    );
}

#[test]
fn tracker_script_tag_percent_encodes_like_encode_uri_component() {
    assert_eq!(
        build_tracker_script_tag("a b&c/ü", "https://x.test"),
        "<script async src=\"https://x.test/api/growth/tracker.js?siteId=a%20b%26c%2F%C3%BC\"></script>"
    );
    // Unreserved characters of encodeURIComponent are kept.
    assert_eq!(
        build_tracker_script_tag("AZaz09-_.!~*'()", "https://x.test"),
        "<script async src=\"https://x.test/api/growth/tracker.js?siteId=AZaz09-_.!~*'()\"></script>"
    );
}

// ---------------------------------------------------------------------------
// build_sdk_snippet goldens
// ---------------------------------------------------------------------------

#[test]
fn sdk_golden_js_client() {
    let snippet = build_sdk_snippet(SdkPlatformId::JsClient, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(
        snippet.title,
        "Cliente JavaScript Ligero + Eventos Declarativos"
    );
    assert_eq!(snippet.filename, "atelier-growth-atelier-021-est001.html");
    assert_eq!(snippet.language, "html");
    assert_eq!(
        snippet.code,
        r##"<!-- 1. Inserción asíncrona sin dependencias (Brand Kit Completo) -->
<script async src="https://studio.atelier.app/api/growth/tracker.js?siteId=atelier-021-est001"></script>

<!-- 2. Marcado declarativo en botones CTA (cero código extra) -->
<a href="/checkout" data-atelier-event="checkout_start">Comprar ahora</a>
<button type="button" data-atelier-event="lead_download">Descargar guía</button>

<!-- 3. Eventos programáticos opcionales -->
<script>
  window.AtelierGrowth?.track('purchase', {
    path: '/gracias',
    utmCampaign: 'lanzamiento_principal'
  });
</script>"##
    );
}

#[test]
fn sdk_golden_node_sdk() {
    let snippet = build_sdk_snippet(SdkPlatformId::NodeSdk, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(snippet.title, "Node.js / Express Server-Side SDK");
    assert_eq!(snippet.filename, "atelier-growth-node.mjs");
    assert_eq!(snippet.language, "javascript");
    assert_eq!(
        snippet.code,
        r##"// Mínimo Node 18+ (fetch nativo, sin dependencias)
const ATELIER_ENDPOINT = 'https://studio.atelier.app/api/growth/collect';
const SITE_ID = 'atelier-021-est001';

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
});"##
    );
}

#[test]
fn sdk_golden_php_sdk() {
    let snippet = build_sdk_snippet(SdkPlatformId::PhpSdk, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(
        snippet.title,
        "PHP 8+ Server-Side SDK (WordPress / Laravel)"
    );
    assert_eq!(snippet.filename, "AtelierGrowthClient.php");
    assert_eq!(snippet.language, "php");
    assert_eq!(
        snippet.code,
        r##"<?php
final class AtelierGrowthClient {
  private string $endpoint = 'https://studio.atelier.app/api/growth/collect';
  private string $siteId = 'atelier-021-est001';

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
$growth->sendEvent('purchase', ['utmSource' => 'instagram', 'utmCampaign' => 'lanzamiento']);"##
    );
}

#[test]
fn sdk_golden_asp_net_core() {
    let snippet = build_sdk_snippet(SdkPlatformId::AspNetCore, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(snippet.title, "ASP.NET Core SDK (C# / IHttpClientFactory)");
    assert_eq!(snippet.filename, "AtelierGrowthService.cs");
    assert_eq!(snippet.language, "csharp");
    assert_eq!(
        snippet.code,
        r##"using System.Net.Http.Json;

public sealed class AtelierGrowthService(HttpClient http)
{
    private const string Endpoint = "https://studio.atelier.app/api/growth/collect";
    private const string SiteId = "atelier-021-est001";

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
// builder.Services.AddHttpClient<AtelierGrowthService>();"##
    );
}

#[test]
fn sdk_golden_asp_net_framework() {
    let snippet = build_sdk_snippet(
        SdkPlatformId::AspNetFramework,
        SITE_ID,
        PRODUCT_TITLE,
        ORIGIN,
    );
    assert_eq!(snippet.title, "ASP.NET Framework (.NET 4.x / C#)");
    assert_eq!(snippet.filename, "AtelierGrowthLegacy.cs");
    assert_eq!(snippet.language, "csharp");
    assert_eq!(
        snippet.code,
        r##"using System.Net.Http;
using System.Text;
using System.Threading.Tasks;

public static class AtelierGrowthTracker
{
    private static readonly HttpClient Client = new HttpClient();
    private const string Endpoint = "https://studio.atelier.app/api/growth/collect";
    private const string SiteId = "atelier-021-est001";

    public static async Task TrackEventAsync(string eventName, string path = "/")
    {
        var json = $"{{\"siteId\":\"{SiteId}\",\"eventName\":\"{eventName}\",\"path\":\"{path}\"}}";
        var content = new StringContent(json, Encoding.UTF8, "application/json");
        await Client.PostAsync(Endpoint, content).ConfigureAwait(false);
    }
}"##
    );
}

#[test]
fn sdk_golden_ios_swift() {
    let snippet = build_sdk_snippet(SdkPlatformId::IosSwift, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(snippet.title, "iOS SDK Nativo (Swift / SwiftUI)");
    assert_eq!(snippet.filename, "AtelierGrowth.swift");
    assert_eq!(snippet.language, "swift");
    assert_eq!(
        snippet.code,
        r##"import Foundation

final class AtelierGrowth {
    static let shared = AtelierGrowth()
    private let endpoint = URL(string: "https://studio.atelier.app/api/growth/collect")!
    private let siteId = "atelier-021-est001"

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
// .onAppear { AtelierGrowth.shared.track(eventName: "page_view", screen: "/curso-modulo-1") }"##
    );
}

#[test]
fn sdk_golden_android_kotlin() {
    let snippet = build_sdk_snippet(SdkPlatformId::AndroidKotlin, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(snippet.title, "Android SDK Nativo (Kotlin / Coroutines)");
    assert_eq!(snippet.filename, "AtelierGrowth.kt");
    assert_eq!(snippet.language, "kotlin");
    assert_eq!(
        snippet.code,
        r##"import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

object AtelierGrowth {
    private const val ENDPOINT = "https://studio.atelier.app/api/growth/collect"
    private const val SITE_ID = "atelier-021-est001"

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
}"##
    );
}

#[test]
fn sdk_golden_cms_plugins() {
    let snippet = build_sdk_snippet(SdkPlatformId::CmsPlugins, SITE_ID, PRODUCT_TITLE, ORIGIN);
    assert_eq!(
        snippet.title,
        "Guías Sin Código para WordPress, Shopify, Webflow y Plataformas de Cursos"
    );
    assert_eq!(snippet.filename, "guias-cms-atelier-021-est001.txt");
    assert_eq!(snippet.language, "text");
    assert_eq!(
        snippet.code,
        r##"SNIPPET ÚNICO PARA TODOS LOS CMS:
<script async src="https://studio.atelier.app/api/growth/tracker.js?siteId=atelier-021-est001"></script>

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
   - Pega el snippet y asigna data-atelier-event="purchase" en tu página de gracias."##
    );
}
