/* NPort — demo data. Replace every export here with real API calls.
   Shapes are the contract the UI renders against. */

// Relay nodes as returned by the control plane registry.
// GET {controlPlane}/nodes → NodeRecord[]
window.NPORT_NODES = [
  { id:'eu-fra', name:'Frankfurt', api:'fra.nport.link', suffix:'.fra.nport.link', region:'EU · DE', plan:'Pro',  cap:25, used:11, ping:18,  status:'up' },
  { id:'eu-ams', name:'Amsterdam', api:'ams.nport.link', suffix:'.ams.nport.link', region:'EU · NL', plan:'Free', cap:3,  used:1,  ping:24,  status:'up' },
  { id:'us-iad', name:'Ashburn',   api:'iad.nport.link', suffix:'.iad.nport.link', region:'US · VA', plan:'Pro',  cap:25, used:24, ping:91,  status:'up' },
  { id:'us-sfo', name:'San Jose',  api:'sfo.nport.link', suffix:'.sfo.nport.link', region:'US · CA', plan:'Free', cap:3,  used:3,  ping:142, status:'full' },
  { id:'ap-sin', name:'Singapore', api:'sin.nport.link', suffix:'.sin.nport.link', region:'AP · SG', plan:'Free', cap:3,  used:0,  ping:0,   status:'down' }
];

// Tunnels this client currently owns. `left` is seconds until auto-cleanup.
window.NPORT_TUNNELS = [
  { id:1, sub:'northloop', host:'localhost',    port:'3000', node:'eu-fra', reqs:412, left:13260 },
  { id:2, sub:'wh-stripe', host:'192.168.1.42', port:'4000', node:'eu-ams', reqs:87,  left:4820  }
];

// Captured traffic. In the app this is a live stream with a ring buffer.
window.NPORT_REQUESTS = [
  { method:'POST', path:'/api/webhooks/stripe', status:200, statusText:'OK', ms:'42ms', size:'1.2 kB', ip:'54.187.174.169', time:'14:22:07',
    headers:[['content-type','application/json'],['stripe-signature','t=1754312527,v1=8f2c…'],['user-agent','Stripe/1.0 (+https://stripe.com/docs/webhooks)'],['x-forwarded-for','54.187.174.169'],['cf-ray','8d21ab4f9e2c-FRA'],['content-length','1214']],
    body:'{\n  "id": "evt_3PqR2xKz9",\n  "type": "payment_intent.succeeded",\n  "data": {\n    "object": {\n      "amount": 4900,\n      "currency": "eur",\n      "customer": "cus_QeT1nZ"\n    }\n  }\n}' },
  { method:'GET', path:'/api/session', status:200, statusText:'OK', ms:'11ms', size:'318 B', ip:'2a02:8108:…:e41', time:'14:22:04',
    headers:[['accept','application/json'],['cookie','sid=…; theme=dark'],['cf-ipcountry','DE'],['cf-ray','8d21ab3c1a80-FRA']],
    body:'{\n  "user": "maria@northloop.eu",\n  "plan": "team",\n  "expires": "2026-08-04T18:20:00Z"\n}' },
  { method:'GET', path:'/_next/static/chunks/main-app.js', status:200, statusText:'OK', ms:'8ms', size:'86 kB', ip:'2a02:8108:…:e41', time:'14:22:03',
    headers:[['accept','*/*'],['cache-control','no-cache'],['cf-ray','8d21ab2f77c1-FRA']],
    body:'// 86 kB of JavaScript — body preview disabled for static assets' },
  { method:'POST', path:'/api/checkout', status:422, statusText:'Unprocessable Entity', ms:'96ms', size:'204 B', ip:'188.34.192.7', time:'14:21:58',
    headers:[['content-type','application/json'],['origin','https://northloop.eu'],['cf-ipcountry','NL']],
    body:'{\n  "error": "validation_failed",\n  "fields": { "vat_id": "invalid checksum" }\n}' },
  { method:'GET', path:'/api/products?limit=24', status:200, statusText:'OK', ms:'27ms', size:'14 kB', ip:'188.34.192.7', time:'14:21:51',
    headers:[['accept','application/json'],['cf-ray','8d21aa90c3b2-FRA']],
    body:'{\n  "items": [ /* 24 products */ ],\n  "total": 318\n}' },
  { method:'DELETE', path:'/api/cart/items/9f21', status:204, statusText:'No Content', ms:'19ms', size:'0 B', ip:'188.34.192.7', time:'14:21:44',
    headers:[['authorization','Bearer eyJhbGciOi…'],['cf-ray','8d21aa4411de-FRA']], body:'(no body)' },
  { method:'GET', path:'/favicon.ico', status:404, statusText:'Not Found', ms:'6ms', size:'0 B', ip:'188.34.192.7', time:'14:21:40',
    headers:[['accept','image/avif,image/webp,*/*']], body:'(no body)' },
  { method:'PUT', path:'/api/orders/8812/address', status:200, statusText:'OK', ms:'61ms', size:'512 B', ip:'92.118.44.10', time:'14:21:31',
    headers:[['content-type','application/json'],['cf-ipcountry','FR']],
    body:'{\n  "city": "Lyon",\n  "postal_code": "69003",\n  "country": "FR"\n}' },
  { method:'POST', path:'/api/webhooks/github', status:500, statusText:'Internal Server Error', ms:'812ms', size:'88 B', ip:'140.82.115.66', time:'14:21:12',
    headers:[['x-github-event','pull_request'],['x-github-delivery','7f3c1a2e-…'],['user-agent','GitHub-Hookshot/8b2c9d']],
    body:'{\n  "error": "handler timeout after 800ms"\n}' }
];

window.NPORT_PRESETS = [
  { name:'Next.js storefront', detail:'nport 3000 -s northloop' },
  { name:'Stripe webhooks',    detail:'nport 4000 -s wh-stripe' },
  { name:'Vite playground',    detail:'nport 5173 -s ui-lab' },
  { name:'Django admin',       detail:'nport 8000 -s admin-preview' }
];

window.NPORT_HISTORY = [
  { url:'northloop.nport.link',     port:'3000', reqs:'412',   when:'Running now' },
  { url:'wh-stripe.nport.link',     port:'4000', reqs:'87',    when:'Running now' },
  { url:'ui-lab.nport.link',        port:'5173', reqs:'1,204', when:'Yesterday' },
  { url:'admin-preview.nport.link', port:'8000', reqs:'63',    when:'Aug 1' },
  { url:'demo-acme.nport.link',     port:'3000', reqs:'2,881', when:'Jul 29' },
  { url:'user-4471.nport.link',     port:'8080', reqs:'12',    when:'Jul 28' }
];

window.NPORT_STARS = 494;
