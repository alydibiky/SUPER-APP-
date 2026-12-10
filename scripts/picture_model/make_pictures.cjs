// Task 25: the 30 test pictures + questions, made for this test (no outside images; free to use, CC0).
// Rendered with Playwright + the app's own IBM Plex fonts (SIL OFL). Usage: node make_pictures.cjs <outdir>
const { chromium } = require("playwright");
const fs = require("fs"), path = require("path");
const out = process.argv[2]; fs.mkdirSync(out, { recursive: true });
const FONTS = path.resolve(__dirname, "../../app/sidecar/files/fonts");
const css = `@font-face{font-family:P;src:url(file://${FONTS}/ibm-plex-sans-latin-400-normal.woff2)}
@font-face{font-family:P;font-weight:600;src:url(file://${FONTS}/ibm-plex-sans-latin-600-normal.woff2)}
@font-face{font-family:A;src:url(file://${FONTS}/ibm-plex-sans-arabic-arabic-400-normal.woff2)}
@font-face{font-family:A;font-weight:600;src:url(file://${FONTS}/ibm-plex-sans-arabic-arabic-600-normal.woff2)}
body{margin:0;width:800px;height:600px;font-family:P,A,sans-serif;display:grid;place-items:center;background:#e9e4da}
.plate{background:linear-gradient(#cfd3d6,#9aa3a8);border:6px solid #555;border-radius:10px;padding:24px 34px;font-size:26px;color:#111;box-shadow:inset 0 0 0 3px #eee;min-width:520px}
.plate b{font-size:34px}.paper{background:#fff;width:640px;padding:30px 36px;font-size:24px;box-shadow:0 4px 18px #0003;line-height:1.6}
[dir=rtl]{font-family:A,P,sans-serif}table{border-collapse:collapse;width:100%}td,th{border:1px solid #333;padding:6px 10px;font-size:22px}
.tag{background:#ffd400;border:4px solid #222;border-radius:12px;padding:20px 30px;font-size:34px;font-weight:600}`;
const E = s => s; // western digits
const AR = s => String(s).replace(/[0-9]/g, d => "٠١٢٣٤٥٦٧٨٩"[d]);
const truck = (x) => `<g transform="translate(${x},330)"><rect width="110" height="55" fill="#1f6fb2"/><rect x="110" y="18" width="40" height="37" fill="#174e7c"/><circle cx="25" cy="62" r="13" fill="#222"/><circle cx="120" cy="62" r="13" fill="#222"/></g>`;
const hat = (x) => `<g transform="translate(${x},300)"><path d="M0 60 Q0 0 60 0 Q120 0 120 60 Z" fill="#f5c400"/><rect x="-12" y="56" width="144" height="12" fill="#d9a900"/></g>`;
const cone = (x) => `<g transform="translate(${x},250)"><path d="M40 0 L80 200 L0 200 Z" fill="#ff6a00"/><rect x="18" y="80" width="44" height="18" fill="#fff"/><rect x="-10" y="196" width="100" height="14" fill="#333"/></g>`;
const svg = (inner, bg = "#cfe6f5") => `<svg width="800" height="600" xmlns="http://www.w3.org/2000/svg"><rect width="800" height="600" fill="${bg}"/><rect y="420" width="800" height="180" fill="#b89b72"/>${inner}</svg>`;
// [file, html, question, required answer tokens (all must appear), language of the picture]
const P = [
 ["01", `<div class="plate"><b>LIEBHERR</b><br>Type: LTM 1100-4.2<br>Serial No.: 088 412<br>Year of manufacture: 2008<br>Max. load: 100 t</div>`, "In which year was this crane made? Answer with the year only.", ["2008"], "en"],
 ["02", `<div class="plate"><b>TADANO</b><br>Model GR-1000XL-4<br>Serial number 559321<br>Rated capacity 100 t</div>`, "What is the serial number on this plate?", ["559321"], "en"],
 ["03", `<div class="paper"><b>Load chart (t)</b><table><tr><th>Radius m</th><th>Boom 21.4 m</th><th>Boom 30.4 m</th></tr><tr><td>8</td><td>34.0</td><td>27.5</td></tr><tr><td>10</td><td>27.0</td><td>22.0</td></tr><tr><td>12</td><td>22.5</td><td>18.5</td></tr><tr><td>14</td><td>18.0</td><td>15.2</td></tr></table></div>`, "From this load chart: what load in tonnes at 12 m radius with the 30.4 m boom?", ["18.5"], "en"],
 ["04", `<div class="tag">HOOK BLOCK<br>SWL 50 t<br>No. HB-2217</div>`, "الحمولة الآمنة (SWL) كام طن؟", ["50"], "en"],
 ["05", `<svg width="800" height="600"><rect width="800" height="600" fill="#ddd"/><circle cx="400" cy="300" r="230" fill="#fff" stroke="#333" stroke-width="14"/>${[0,50,100,150,200,250,300].map((v,i)=>{const a=(-225+i*45)*Math.PI/180;return `<text x="${400+175*Math.cos(a)}" y="${312+175*Math.sin(a)}" font-size="34" text-anchor="middle" font-family="P">${v}</text>`}).join("")}<text x="400" y="420" font-size="40" text-anchor="middle" font-family="P">bar</text><line x1="400" y1="300" x2="${400+190*Math.cos((-225+180/50*45)*Math.PI/180)}" y2="${300+190*Math.sin((-225+180/50*45)*Math.PI/180)}" stroke="#c00" stroke-width="10"/><circle cx="400" cy="300" r="18" fill="#333"/></svg>`, "What pressure does this gauge show, in bar? The needle is between two numbers; give your best reading as one number.", ["180"], "en"],
 ["06", `<div class="tag" style="background:#ff8c1a">SHACKLE<br>WLL 8.5 t<br>Grade 6</div>`, "What is the WLL on this shackle tag?", ["8.5"], "en"],
 ["07", `<div class="plate">Truck GVW plate<br>Max axle load (rear): 12,000 kg<br>Max axle load (front): 7,100 kg</div>`, "What is the maximum REAR axle load in kg?", ["12000"], "en"],
 ["08", `<div class="tag" style="background:#ddd">WIRE ROPE<br>Ø 22 mm · 6x36 IWRC<br>MBL 39.4 t</div>`, "قطر السلك كام مللي؟", ["22"], "en"],
 ["09", `<div class="paper" dir="rtl"><b>فاتورة رقم ${AR(147)}</b><br>العميل: شركة دلتا للصلب<br>الإجمالي قبل الضريبة: ${AR("275,215.00")} جنيه<br>ضريبة القيمة المضافة ${AR(14)}٪: ${AR("38,530.10")} جنيه<br><b>الإجمالي: ${AR("313,745.10")} جنيه</b></div>`, "What is the final total (الإجمالي) on this invoice? Write the number.", ["313745.10"], "ar"],
 ["10", `<div class="tag" style="background:#e30000;color:#fff" dir="rtl">ممنوع الوقوف<br>تحت الحمولة</div>`, "اكتب أول كلمة مكتوبة في اللافتة.", ["ممنوع"], "ar"],
 ["11", `<div class="paper" dir="rtl">القاهرة في ${AR(15)} ديسمبر ${AR(2026)}<br>السادة / شركة النيل للرافعات<br>تحية طيبة وبعد،<br>نرجو التكرم بإرسال عرض سعر لونش ${AR(100)} طن.</div>`, "What is the date of this letter? Give day, month and year.", ["15", "2026"], "ar"],
 ["12", `<div class="paper" dir="rtl"><b>عرض سعر</b><br>من: شركة النيل للرافعات<br>إلى: مصنع السلام<br>المدة: ${AR(6)} أيام</div>`, "What is the name of the company the offer is FROM?", ["النيل"], "ar"],
 ["13", `<div class="paper" dir="rtl"><b>إذن تسليم</b><br>الصنف: كمرات حديد<br>عدد القطع: ${AR(24)}<br>الموقع: العين السخنة</div>`, "كام قطعة في إذن التسليم؟", ["24"], "ar"],
 ["14", `<div class="paper" dir="rtl" style="width:520px"><b>م/ سمير عادل</b><br>مدير المواقع<br>موبايل: ${AR("01002345678")}</div>`, "What is the mobile number on this card? Write it in Western digits.", ["01002345678"], "ar"],
 ["15", `<div class="paper" dir="rtl"><b>تصريح عمل بالموقع</b><br>رقم التصريح: ${AR(5591)}<br>ساري حتى: ${AR("31/12/2026")}</div>`, "رقم التصريح كام؟", ["5591"], "ar"],
 ["16", `<div class="paper" dir="rtl"><table><tr><th>الونش</th><th>الحمولة (طن)</th></tr><tr><td>ليبهير ${AR(1100)}</td><td>${AR(100)}</td></tr><tr><td>تادانو ${AR(2200)}</td><td>${AR(220)}</td></tr><tr><td>جروف ${AR(5)}</td><td>${AR(60)}</td></tr></table></div>`, "From the table: how many tonnes is the SECOND crane?", ["220"], "ar"],
 ["17", `<div class="paper" dir="rtl">قيمة الأعمال: ${AR("12,500")} جنيه<br>ضريبة القيمة المضافة ${AR(14)}٪ = ${AR("1,750")} جنيه<br>الإجمالي = ${AR("14,250")} جنيه</div>`, "كام قيمة الضريبة بالجنيه؟", ["1750"], "ar"],
 ["18", `<div class="paper" dir="rtl"><b>العنوان</b><br>المنطقة الصناعية، العين السخنة، محافظة السويس</div>`, "Which governorate (محافظة) is written in the address?", ["السويس"], "ar"],
 ["19", `<div class="paper"><b>INVOICE / فاتورة</b><br>Crane hire 6 days<br><span dir="rtl">ونش ${AR(50)} طن لمدة ${AR(6)} أيام</span><br><b>Total EGP 14,250.00</b></div>`, "What is the total in EGP?", ["14250"], "mix"],
 ["20", `<div class="paper"><b>RECEIPT</b><br>Date: 09/12/2026<br>Received from Delta Steel Co.<br>Amount: 2,000 EGP</div>`, "What is the amount received?", ["2000"], "mix"],
 ["21", `<div class="paper" style="width:520px"><b>Samir Adel</b><br>Site Manager · <span dir="rtl">مدير المواقع</span><br>Nile Cranes Co.</div>`, "What is the person's first name?", ["samir"], "mix"],
 ["22", `<div class="paper"><table><tr><th>Item</th><th>Qty</th></tr><tr><td>Shackles 8.5 t</td><td>3</td></tr><tr><td>Slings 5 m</td><td>5</td></tr><tr><td>Spreader bar</td><td>2</td></tr></table></div>`, "How many items in total (add the quantities)?", ["10"], "mix"],
 ["23", `<div class="tag" style="background:#0a6b2e;color:#fff;font-size:40px">Port Said <span dir="rtl">بورسعيد</span><br>42 km</div>`, "How far is Port Said according to the sign, in km?", ["42"], "mix"],
 ["24", `<div class="paper"><b>Technical data</b><br>Engine power: 400 kW<br>Max. speed: 85 km/h<br>Total weight: 60 t</div>`, "قوة الموتور كام كيلووات؟", ["400"], "mix"],
 ["25", svg([60,230,400,570].map(truck).join("")), "How many trucks are in this picture? Answer with a number.", ["4"], "scene"],
 ["26", svg(`<rect x="300" y="120" width="40" height="300" fill="#f5c400"/><rect x="300" y="120" width="380" height="30" fill="#f5c400"/><line x1="640" y1="150" x2="640" y2="330" stroke="#333" stroke-width="4"/><rect x="250" y="400" width="160" height="30" fill="#f5c400"/>`), "What colour is the crane? One word.", ["yellow"], "scene"],
 ["27", svg(`<path d="M400 120 L600 470 L200 470 Z" fill="#ffd400" stroke="#222" stroke-width="14"/><text x="400" y="420" font-size="200" text-anchor="middle" font-family="P" font-weight="600">!</text>`, "#eee"), "What shape is this warning sign? One word.", ["triangle"], "scene"],
 ["28", svg([140,340,540].map(hat).join("")), "كام خوذة في الصورة؟", ["3"], "scene"],
 ["29", `<svg width="800" height="600"><rect width="800" height="600" fill="#eee"/><circle cx="400" cy="300" r="220" fill="#fff" stroke="#222" stroke-width="12"/>${Array.from({length:12},(_,i)=>{const a=(i+1)*30*Math.PI/180-Math.PI/2;return `<text x="${400+180*Math.cos(a)}" y="${314+180*Math.sin(a)}" font-size="38" text-anchor="middle" font-family="P">${i+1}</text>`}).join("")}<line x1="400" y1="300" x2="400" y2="140" stroke="#222" stroke-width="8"/><line x1="400" y1="300" x2="510" y2="300" stroke="#222" stroke-width="14"/></svg>`, "What time does this clock show? Answer like 3:00.", ["3:00"], "scene"],
 ["30", svg([80,250,420,590,330].map((x,i)=>cone(i===4?x-30:x).replace("translate("+(i===4?x-30:x)+",250)","translate("+(i===4?x-30:x)+","+(i===4?130:250)+")")).join("")), "How many traffic cones are there? Answer with a number.", ["5"], "scene"],
];
(async () => {
  const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 800, height: 600 } });
  const qa = [];
  for (const [f, html, q, a, lang] of P) {
    await p.setContent(`<!doctype html><meta charset=utf-8><style>${css}</style><body>${html}</body>`, { waitUntil: "load" });
    await p.evaluate(() => document.fonts.ready); await p.waitForTimeout(80);
    await p.screenshot({ path: path.join(out, f + ".png") });
    qa.push({ file: f + ".png", question: q, answer: a, kind: lang, licence: "made for this test (CC0)" });
  }
  fs.writeFileSync(path.join(out, "qa.json"), JSON.stringify(qa, null, 1));
  await b.close(); console.log(qa.length, "pictures");
})();
