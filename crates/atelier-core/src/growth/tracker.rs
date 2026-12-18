//! Tracker JavaScript emitter.
//!
//! Ports the `/api/growth/tracker.js` handler of `server.ts`. The script body
//! is the template literal of the server, line for line; only the two
//! interpolations (`JSON.stringify(siteId)` and `JSON.stringify(endpoint)`)
//! are substituted. Lines are joined with explicit `\n` escapes instead of a
//! raw multi-line literal so a CRLF checkout cannot change the emitted bytes.

/// Placeholder of the JSON-encoded site identifier.
const SITE_ID_PLACEHOLDER: &str = "__ATELIER_SITE_ID__";
/// Placeholder of the JSON-encoded collect endpoint.
const ENDPOINT_PLACEHOLDER: &str = "__ATELIER_ENDPOINT__";

/// Emits the first-party tracker script of a site.
///
/// `origin` is the public origin of the server, for example
/// `https://studio.atelier.app`; it replaces the `protocol://host` the
/// TypeScript server derived from the request. An empty origin emits the
/// relative endpoint `/api/growth/collect`.
#[must_use]
pub fn tracker_script(site_id: &str, origin: &str) -> String {
    let origin = origin.trim_end_matches('/');
    let endpoint = if origin.is_empty() {
        "/api/growth/collect".to_string()
    } else {
        format!("{origin}/api/growth/collect")
    };
    TRACKER_TEMPLATE
        .replace(SITE_ID_PLACEHOLDER, &json_string(site_id))
        .replace(ENDPOINT_PLACEHOLDER, &json_string(&endpoint))
}

/// `JSON.stringify` of a string: the JSON encoding with no surrounding
/// escaping of non-ASCII characters.
fn json_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

/// The template literal of `server.ts`, with the two `${...}` interpolations
/// replaced by placeholders.
const TRACKER_TEMPLATE: &str = concat!(
    "(function(w,d){\n",
    "  if(w.AtelierGrowth)return;\n",
    "  var SITE_ID=__ATELIER_SITE_ID__;\n",
    "  var ENDPOINT=__ATELIER_ENDPOINT__;\n",
    "  var params=new URLSearchParams(w.location.search||'');\n",
    "  function send(eventName,extra){\n",
    "    try{\n",
    "      var payload=Object.assign({\n",
    "        siteId:SITE_ID,\n",
    "        eventName:String(eventName||'page_view').slice(0,64),\n",
    "        path:w.location.pathname||'/',\n",
    "        referrer:d.referrer||'',\n",
    "        utmSource:params.get('utm_source')||'',\n",
    "        utmMedium:params.get('utm_medium')||'',\n",
    "        utmCampaign:params.get('utm_campaign')||'',\n",
    "        utmContent:params.get('utm_content')||'',\n",
    "        utmTerm:params.get('utm_term')||'',\n",
    "        locale:(navigator.language||'es').slice(0,5)\n",
    "      },extra||{});\n",
    "      var body=JSON.stringify(payload);\n",
    "      if(navigator.sendBeacon){\n",
    "        navigator.sendBeacon(ENDPOINT,new Blob([body],{type:'text/plain'}));\n",
    "      }else{\n",
    "        fetch(ENDPOINT,{method:'POST',headers:{'Content-Type':'application/json'},body:body,keepalive:true}).catch(function(){});\n",
    "      }\n",
    "    }catch(_e){}\n",
    "  }\n",
    "  w.AtelierGrowth={track:send,siteId:SITE_ID};\n",
    "  if(d.readyState==='complete'||d.readyState==='interactive'){send('page_view');}\n",
    "  else{d.addEventListener('DOMContentLoaded',function(){send('page_view');});}\n",
    "  d.addEventListener('click',function(ev){\n",
    "    var el=ev.target&&ev.target.closest?ev.target.closest('[data-atelier-event]'):null;\n",
    "    if(el){send(el.getAttribute('data-atelier-event'));}\n",
    "  });\n",
    "  w.addEventListener('error',function(ev){\n",
    "    send('js_error',{statusCode:500,errorMessage:String((ev&&ev.message)||'Script Error').slice(0,200)});\n",
    "  });\n",
    "})(window,document);",
);
