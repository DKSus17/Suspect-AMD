const { test, expect } = require("@playwright/test");
const { AxeBuilder } = require("@axe-core/playwright");
const repo = "https://github.com/DKSus17/Suspect-AMD";
const launcher = "VIctory-Suspect-Launcher.exe";
const errors = new WeakMap();

test.beforeEach(async ({page}) => {
  const failed = [];
  errors.set(page, failed);
  page.on("pageerror", e => failed.push(e.message));
  // Keep the computer clipboard untouched, even during the production smoke test.
  await page.addInitScript(() => Object.defineProperty(navigator, "clipboard", {
    value: {writeText: async text => {window.copied = text;}}
  }));
});
test.afterEach(async ({page}) => expect(errors.get(page)).toEqual([]));

async function open(page) {
  expect((await page.goto("./")).status()).toBe(200);
  await expect(page.locator("#catalog .bundle").first()).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}
async function audit(page) {
  const result = await new AxeBuilder({page}).withTags(["wcag2a","wcag2aa","wcag21a","wcag21aa"]).analyze();
  const issues = result.violations.map(v => [v.id, v.nodes.slice(0,6).map(n => [n.target, n.failureSummary])]);
  expect(issues).toEqual([]);
}
async function fits(page) {
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
}
async function capture(page, name) {
  const bytes = await page.screenshot({path:"artifacts/" + name + ".png", animations:"disabled"});
  expect(bytes.readUInt32BE(16)).toBe(page.viewportSize().width);
  expect(bytes.readUInt32BE(20)).toBe(page.viewportSize().height);
}

for (const [name,width,height] of [["desktop",1440,900], ["mobile",390,844]]) {
  test(name + " layout, navigation and accessibility",async ({page})=>{
    await page.setViewportSize({width,height});
    await open(page);
    await expect(page.locator("html")).toHaveAttribute("lang","en");
    expect(await page.locator(".coast").evaluate(i=>i.complete && i.naturalWidth>0)).toBeTruthy();
    await fits(page);
    await capture(page,name);
    if(width<1000) await page.click("#menu");
    await page.click('#primary [href="#downloads"]');
    await expect(page.locator("#downloads h2")).toBeInViewport();
    await capture(page,name+"-downloads");
    await page.mouse.move(0,0);
    await page.evaluate(()=>location.hash="#compatibility");
    await expect(page.locator("#plan-heading")).toBeInViewport();
    await capture(page,name+"-settings");
    await audit(page);
  });
}
test("narrow phones, tablets and laptops fit their viewports", async ({page}) => {
  await open(page);
  for(const width of [320,360,375,430,640,768,820,960,1001,1024,1161,1280,1920]){
    await page.setViewportSize({width,height:820});
    await fits(page);
    const collisions = await page.evaluate(()=> {
      const blocks = [...document.querySelectorAll(".bar > *, .hero .buttons a, .settings-grid > *, .file-row:first-of-type > *, .stats div")];
      return blocks.filter(a=>blocks.some(b=>{
        if(a===b||a.parentElement!==b.parentElement||a.classList.contains("size")||b.classList.contains("size"))return false;
        const x=a.getBoundingClientRect(), y=b.getBoundingClientRect();
        return Math.min(x.bottom,y.bottom)>Math.max(x.top,y.top)+1 && Math.min(x.right,y.right)>Math.max(x.left,y.left)+1;
      })).map(el=>el.className || el.tagName);
    });
    expect(collisions,"width "+width).toEqual([]);
  }
});
test("setup guides, keyboard gallery and walkthrough", async ({page})=>{
  await open(page);
  await page.click('.hero [data-setup="windows"]');
  await expect(page.locator("#windows")).toBeVisible();
  for(const tab of ["trouble","remove","windows"]) {
    await page.click("[data-platform="+tab+"]");
    await expect(page.locator("#"+tab)).toBeVisible();
  }
  await audit(page);
  await page.keyboard.press("Escape");
  await page.click("#expand");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#viewer-title")).toContainText("Graphics");
  await page.keyboard.press("Escape");
  await page.click("#start-demo");
  await expect(page.locator("#viewer-title")).toContainText("Play");
  await expect(page.locator(".demo-nav button")).toHaveCount(7);
  for(let i=0;i<7;i++){
    await page.locator(".demo-nav button").nth(i).click();
    await page.locator("#large").evaluate(img=>img.decode());
    await expect(page.locator("#viewer-title")).toContainText((i+1)+" / 7");
    for(const point of await page.locator(".hot").all()){
      await point.click();
      await expect(page.locator(".demo-note strong")).toHaveCount(1);
    }
    if (!i) await capture(page,"walkthrough");
  }
  await audit(page);
  await page.setViewportSize({width:360,height:720});
  await page.locator(".demo-nav button").nth(5).click();
  await page.locator(".hot").first().click();
  await expect(page.locator(".demo-note")).toContainText("copy");
  await capture(page,"mobile-walkthrough");
  await page.click("#viewer [data-close]");
  await expect(page.locator("#viewer")).not.toBeVisible();
});
test("graphics recommendations, preferences and reset", async ({page})=>{
  await open(page);
  const output=page.locator("#results");
  await expect(output).toContainText("FSR 3.1 · ");
  await expect(output).toContainText("FSR available");
  for(const gpu of await page.locator("#model option").allTextContents()) {
    await page.selectOption("#model",gpu);
    await expect(page.locator("#plan-heading")).toContainText(gpu);
    await expect(output).not.toContainText(/NaN|undefined/);
  }
  await page.selectOption("#model","RX 9070 XT");
  await expect(output).toContainText("FSR 4 · ");
  await expect(page.locator("#gpu-tip")).toContainText("RX 9000");
  await page.selectOption("#resolution","3840×2160");
  await page.selectOption("#vram","24");
  await page.selectOption("#priority","Ultra");
  await expect(output).toContainText("FSR 4 · Ultra quality");
  await expect(output).toContainText("Ray tracingLight");
  await page.selectOption("#device","battery");
  await page.selectOption("#priority","Competitive");
  await page.click("#copy-plan");
  expect(await page.evaluate(()=>window.copied)).toContain("Frame generation — Off");
  await page.click("#config [type=reset]");
  await expect(page.locator("#plan-heading")).toContainText("RX 7800 XT · Balanced");
});
test("roadmap and FAQ",async({page})=>{
  await open(page);
  for (const topic of await page.locator("#road-picks button").all()) {
    await topic.click();
    await expect(page.locator("#road-name")).toHaveText(await topic.locator(".topic").innerText());
  }
  await page.evaluate(()=>location.hash="#roadmap");
  await capture(page,"roadmap");
  for(const faq of await page.locator("#support details").all()){
    await faq.locator("summary").click();
    await expect(faq.locator("p")).toBeVisible();
  }
});
test("all releases, file targets and checksums match the published catalog",async({page})=>{
  const data = page.waitForResponse(resp=>resp.url().endsWith("/catalog.json"));
  await open(page);
  const catalog=await (await data).json();
  await expect(page.locator(".hero .main")).toHaveAttribute("href",repo+"/releases/latest/download/"+launcher);
  await expect(page.locator("#stable")).toHaveText(catalog.releases[0].tag);
  await page.route("https://api.github.com/repos/DKSus17/Suspect-AMD**",route=>{
    const releases=catalog.releases.map(r=>({tag_name:r.tag,assets:r.files.map(()=>({state:"uploaded",download_count:1}))}));
    return route.fulfill({json:route.request().url().includes("/releases?") ? releases : {stargazers_count:123}});
  });
  await page.click("#refresh");
  await expect(page.locator("#count-status")).toContainText("Counters updated");
  await expect(page.locator("#stars")).toHaveText("123");
  await expect(page.locator("#downloads-count")).toHaveText(String(catalog.releases.flatMap(r=>r.files).length));
  await page.route("https://api.github.com/repos/DKSus17/Suspect-AMD**",route=>route.abort());
  await page.click("#refresh");
  await expect(page.locator("#count-status")).toContainText("unavailable");
  await expect(page.locator("#stars")).toHaveText("123");
  expect(catalog.releases.map(r=>r.tag)).toEqual(expect.arrayContaining(["v1.0.0-beta"]));
  for (const [i,r] of catalog.releases.entries()){
    const panel=page.locator(".bundle").nth(i);
    if(i) await panel.locator("summary").click();
    await expect(panel.locator(".file-row")).toHaveCount(r.files.length);
    for(const f of r.files){
      const row=panel.getByRole("link",{name:"Download "+f.name,exact:true}).locator("..");
      await expect(row.locator(".get")).toHaveAttribute("href",repo+"/releases/download/"+r.tag+"/"+encodeURIComponent(f.name));
      await row.locator(".hash").click();
      expect(await page.evaluate(()=>window.copied)).toBe(f.sha);
      expect(f.sha).toMatch(/^[a-f0-9]{64}$/);
    }
  }
});

test("download fallback and nested 404 routes",async({page})=>{
  await page.route("**/catalog.json",route=>route.abort());
  await page.goto("./");
  await expect(page.locator("#synced")).toContainText("unavailable");
  await expect(page.locator("#catalog a")).toHaveAttribute("href",repo+"/releases/latest");
  await expect(page.locator(".hero .main")).toHaveAttribute("href",repo+"/releases/latest/download/"+launcher);
  const response=await page.goto("./unknown/path/");
  expect(response.status()).toBe(404);
  await expect(page.locator("h1")).toHaveText("404");
  await expect(page.locator(".coast")).toHaveJSProperty("complete",true);
  await page.click(".main");
  await expect(page.locator("#product")).toBeVisible();
});

test("motion preferences, parallax and mobile menu keyboard controls",async({page})=>{
  await page.emulateMedia({reducedMotion:"no-preference"});
  await open(page);
  await page.evaluate(()=>scrollTo({top:240,behavior:"instant"}));
  await expect(page.locator("header")).toHaveClass(/scrolled/);
  const drift=()=>page.locator(".coast").evaluate(el=>parseFloat(el.style.getPropertyValue("--drift")));
  await expect.poll(drift).toBeGreaterThan(0);
  await page.emulateMedia({reducedMotion:"reduce"});
  await expect.poll(drift).toBe(0);
  await page.setViewportSize({width:390,height:844});
  await page.locator("#menu").focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#primary a").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#menu")).toBeFocused();
  await expect(page.locator("#primary")).toBeHidden();
});

test("Fluxer is the only community that is linked",async({page})=>{
  await open(page);
  for(const place of [".nav-actions .icon-link",".community .btn.main"]) await expect(page.locator(place)).toHaveAttribute("href","https://fluxer.gg/yH120KAu");
  for(const other of ["discord.gg","patreon"]) expect(await page.content()).not.toContain(other);
});

test("the beta says that nobody has tested it, and no other edition's figures are here",async({page})=>{
  await open(page);
  await expect(page.locator("#engine-100")).toContainText("We have no Radeon");
  await expect(page.locator("#release-100")).toContainText("has not been tested on a Radeon");
  await expect(page.locator("#release-100-links a")).toHaveCount(4);
  await expect(page.locator("[data-latest-engine]").first()).toHaveAttribute("href",repo+"/releases/download/v1.0.0-beta/VIctory-Suspect-Engine-1.0.0-beta.zip");
  expect(await page.locator("main").innerText()).not.toMatch(/RTX|GTX|DLSS|\d FPS/);
});
