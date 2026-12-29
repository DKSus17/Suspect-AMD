"use strict";

const repo = "https://github.com/DKSus17/Suspect-AMD";
const prefersLess = matchMedia("(prefers-reduced-motion: reduce)");
function updateHeader() {
  $("header").classList.toggle("scrolled", scrollY > 24);
  if (scrollY <= innerHeight + 200) {
    $(".coast").style.setProperty("--drift", prefersLess.matches ? "0px" : Math.min(24, scrollY * 0.065) + "px");
  }
}
addEventListener("scroll", updateHeader, { passive:true });
prefersLess.addEventListener("change", updateHeader);
updateHeader();
if ("IntersectionObserver" in window) {
  const appear = new IntersectionObserver(entries => {
    for (const entry of entries) if (entry.isIntersecting) {
      entry.target.classList.add("arrive");
      appear.unobserve(entry.target);
    }
  }, {rootMargin:"0px 0px -2% 0px"});
  all(".section-top, .plan, .backstage, .community .wrap").forEach(el => appear.observe(el));
}

function make(tag, text, cls) {
  const el = document.createElement(tag);
  if (text) el.textContent = text;
  if (cls) el.className = cls;
  return el;
}
function link(text, href, cls) {
  const a = make("a", text, cls);
  a.href = href;
  a.relList.add("noreferrer");
  return a;
}
async function copyText(button, value) {
  const label = button.dataset.original || button.textContent;
  button.dataset.original = label;
  clearTimeout(button.copyTimer);
  try {
    await navigator.clipboard.writeText(value);
    button.textContent = "Copied";
    button.copyTimer = setTimeout(() => {button.textContent = label;}, 1800);
  } catch {
    button.textContent = label;
    window.prompt("Select and copy the text", value);
  }
}

// Suggested settings assume an unknown OS memory budget.
const model = $("#model");
const config = $("#config");
const textOf = id => $(id).value;
function renderPlan() {
  const name = model.value;
  const series = +name[3];
  const variant = +name[4];
  const better = /XT/.test(name) ? 1 : 0;
  const [width,height] = textOf("#resolution").split("×").map(Number);
  const pref = $("#priority").selectedIndex - 2;
  const memory = +textOf("#vram");
  const laptop = textOf("#device") !== "desktop";
  const battery = textOf("#device") === "battery";
  // By where each card stands in its family. They are not measurements.
  const ranks = {
    6: {4:0,5:0,6:1,7:2,8:3+better,9:4},
    7: {6:2,7:3,8:4,9:5},
    9: {0:3,6:3,7:5}
  };
  const base = series === 9 ? ranks[9][name[5]] : ranks[series][variant];
  const cost = height<=900 ? -1 : height<=1200 ? 0 : height<=1600 ? 1 : 2;
  const rank = Math.max(0,base-Number(laptop));
  const q = Math.max(0,Math.min(8,rank-cost-Number(width*9>height*20)-Number(battery)+pref));
  const modes = ["Performance","Balanced","Quality","Ultra quality","Native"];
  const wanted = [0,0,1,2,2,3,4,4,4][q];
  const mode = [0.5,0.59,2/3,0.77,1].findIndex((factor,i) => i>=wanted && factor*height>=540);
  const textures = memory<=4 ? "2 levels down" :
    memory>=10 || (memory===8 && pref>0 && height<=1080) ? "Full" : "1 level down";
  const ray = Math.min(memory<=8 ? 0 : memory<=12 ? 1 : 2, q<=3 ? 0 : q<=5 ? 1 : 2);
  const fg = pref===-2 || memory<=6 ? "Off" : "FSR available";
  const rows = [
    ["Upscaling",(series===9 ? "FSR 4" : "FSR 3.1")+" · "+modes[mode]],
    ["Texture detail",textures],["Ray tracing",["Off","Light","Full"][ray]],
    ["Draw distance",[40,50,60,80,100,100,100,125,125][q]+"%"],
    ["FPS mode",q<=2?"On":"Off"],["Frame generation",fg]
  ];
  const limit = memory<=4 ? 900 : memory<=8 ? 1080 : memory<=16 ? 1440 : 2160;
  const note = [];
  if (height>limit) note.push("This resolution exceeds the starting range for the selected memory tier.");
  if (pref===-2) note.push("Competitive favors lower latency and turns motion blur off.");
  note.push("A starting point worked out from the card’s range, not measured on it.");
  $("#plan-heading").textContent = name+" · "+textOf("#priority");
  $("#results").replaceChildren(...rows.map(([k,v])=>{
    const row=make("div");
    row.append(make("dt",k),make("dd",v));
    return row;
  }));
  $("#plan-note").textContent=note.join(" ");
  $("#copy-plan").onclick=()=>copyText($("#copy-plan"),[
    "VIctory Suspect · "+$("#plan-heading").textContent,
    textOf("#resolution")+" · "+memory+" GB · "+$("#device").selectedOptions[0].textContent,
    ...rows.map(row=>row.join(" — ")),...note
  ].join("\n"));
  families[series===9 ? 2 : series-6].click();
}
config.addEventListener("change",renderPlan);
config.addEventListener("reset",()=>setTimeout(renderPlan,0));
config.addEventListener("submit",event=>event.preventDefault());
renderPlan();

// Percentages of the 1320 × 820 launcher previews.
const hotspotData = [
  [[2.6,43.4,"Play","Start the selected engine. On the first run, making the shaders can take half an hour or more."],[32,43.4,"Launch options","Choose how to start this session."]],
  [[13.5,32.7,"Picture mode","Select a preset for the whole picture."],[13.5,39.1,"Texture detail","Lower it if the card’s memory is full."],[13.5,45.4,"Ray tracing","Choose Off, Light or Full."]],
  [[12,32.7,"Upscaling","Choose AMD FSR or Intel XeSS, or turn it off."],[16.5,51.8,"Frame generation","Adds pictures between those of the game. It also adds delay."]],
  [[19,65.8,"Video memory budget","Set a limit for graphics memory."],[2.6,78.5,"Optimize my PC","The launcher chooses settings for your card and your screen."]],
  [[47,37.5,"In-game menu","Turn on SUSPECT Menu and press Insert in story mode. Make a copy of your save first."],[49.4,53.3,"Radio & emotes","Review the optional downloads."]],
  [[48.7,32,"Automatic backups","A copy is kept after each session, if something new was saved."],[41.8,46.1,"Current save","Make a copy now, before you try something."],[25,72,"Import ZIP","Bring back a copy that you kept in a ZIP."]],
  [[43.8,54,"Language","Choose a launcher language."],[43.4,59.8,"Game folder","Select the folder that has your own copy of the game."]]
];
const demoButtons = choices.map((choice,i)=>{
  const button = make("button",choice.querySelector("strong").textContent);
  button.onclick = ()=>showSlide(i);
  $(".demo-nav").append(button);
  return button;
});
function syncDemo() {
  if (!viewer.classList.contains("demo")) return;
  select(demoButtons,slide);
  const note=$(".demo-note");
  note.textContent="Select a numbered point to learn what the control does.";
  const spots=$("#spots");
  spots.replaceChildren();
  const hot = hotspotData[slide].map(([x,y,name,description],i)=>{
    const button=make("button",String(i+1),"hot");
    button.style.left=x+"%";
    button.style.top=y+"%";
    button.setAttribute("aria-label",(i+1)+". "+name);
    button.title=name;
    button.setAttribute("aria-pressed","false");
    button.onclick=()=>{
      select(hot,i);
      note.replaceChildren(make("strong",name+" — "),document.createTextNode(description));
    };
    return button;
  });
  spots.append(...hot);
}
$("#start-demo").onclick=()=>{
  viewer.classList.add("demo");
  $(".demo-panel").hidden=false;
  $("#spots").hidden=false;
  viewer.showModal();
  showSlide(0);
};
viewer.addEventListener("close",()=>{
  viewer.classList.remove("demo");
  $(".demo-panel").hidden=true;
  $("#spots").hidden=true;
});

const roads=all("#road-picks button");
const questions=[
  ["Untested","Say which card and which version of AMD Software you have, and whether the game reaches the title screen. Add the ZIP of Tools → Diagnostics → Create report."],
  ["Untested","With an RX 9000, check in F10 that FSR 4 is what is running, and tell us whether the picture is right when you move fast."],
  ["Untested","Note any trail behind cars and signs while you drive, and say the frame rate you had without it."],
  ["Untested","Play for an hour or more. Note the exact time of any stall or closing, and whether the memory in F9 keeps growing."]
];
roads.forEach((button,i)=>button.onclick=()=>{
  select(roads,i);
  $("#road-name").textContent=button.querySelector(".topic").textContent;
  $("#road-status").textContent=questions[i][0];
  $("#road-help").textContent=questions[i][1];
});

// The deployment job obtains a fresh snapshot from GitHub. No browser token is used.
const formatDate=iso=>new Date(iso).toLocaleDateString("en-US",{month:"short",day:"numeric",year:"numeric",timeZone:"UTC"});
const sizeOf=bytes=>bytes>=1048576?(bytes/1048576).toFixed(1)+" MiB":bytes>=1024?(bytes/1024).toFixed(1)+" KiB":bytes+" bytes";
function fileInfo(name) {
  if (name==="VIctory-Suspect-Launcher.exe") return [0,"Windows launcher"];
  if (/^VIctory-Suspect-Engine-\d+\.\d+\.\d+(-beta)?\.zip$/.test(name)) return [1,"Engine ZIP"];
  if (name==="SHA256SUMS.txt") return [2,"Checksum list"];
  if (name==="README.txt") return [3,"English instructions"];
  if (name==="LEEME.txt") return [4,"Spanish instructions"];
  if (name.endsWith("-licenses.zip")) return [5,"Licenses"];
  if (name.endsWith("-source.zip")) return [6,"Project source"];
  if (name==="stable.json") return [11,"Signed update list"];
  if (name==="stable.json.sig") return [12,"Update signature"];
  return [13,"Release file"];
}
function fileRow(asset) {
  const label=fileInfo(asset.name)[1];
  const row=make("div",null,"file-row");
  const about=make("div");
  about.append(make("strong",label),make("small",asset.name));
  const size=make("span",sizeOf(asset.size),"size");
  size.title=asset.size.toLocaleString("en-US")+" bytes";
  const copy=make("button","Copy SHA-256","hash");
  copy.setAttribute("aria-label","Copy SHA-256 for "+asset.name);
  copy.onclick=()=>{
    copyText(copy,asset.sha);
    $("#copy-status").textContent="SHA-256 for "+asset.name+" — "+asset.sha;
  };
  const button=link("Download",asset.url,"get");
  button.setAttribute("aria-label","Download "+asset.name);
  button.append($(".hero .main svg").cloneNode(true));
  row.append(about,size,copy,button);
  return row;
}
// An explicit refresh reads public counters without sending cookies or changing download links.
async function updateCounts(data) {
  const button=$("#refresh");
  const status=$("#count-status");
  button.disabled=true;
  status.textContent="Checking GitHub…";
  const api="https://api.github.com/repos/DKSus17/Suspect-AMD";
  async function get(path) {
    const response=await fetch(api+path,{credentials:"omit",referrerPolicy:"no-referrer",cache:"no-cache",signal:AbortSignal.timeout(9000)});
    if (!response.ok) throw new Error("Missing GitHub statistics");
    return response.json();
  }
  try {
    const [project, releases]=await Promise.all([get(""),get("/releases?per_page=100")]);
    const stable=releases.filter(r=>!r.draft && !r.prerelease && /^v\d+\.\d+\.\d+(-beta)?$/.test(r.tag_name));
    const matches=stable.length===data.releases.length && data.releases.every(r=>stable.some(s=>s.tag_name===r.tag));
    if (!matches) {
      status.textContent="The list of releases has changed. See All releases for the latest files.";
      return;
    }
    const files=stable.flatMap(r=>r.assets).filter(a=>a.state==="uploaded");
    const count=files.reduce((total,file)=>total+file.download_count,0);
    if (!Number.isSafeInteger(count) || !Number.isSafeInteger(project.stargazers_count)) throw new Error();
    $("#stars").textContent=project.stargazers_count.toLocaleString("en-US");
    $("#downloads-count").textContent=count.toLocaleString("en-US");
    status.textContent="Counters updated at "+new Date().toISOString().slice(11,16)+" UTC.";
  } catch {
    status.textContent="GitHub is unavailable. Showing the last known counts.";
  } finally {
    button.disabled=false;
  }
}
function showCatalog(data) {
  $("#refresh").hidden=false;
  $("#refresh").onclick=()=>updateCounts(data);
  const latest=data.releases[0];
  const exe=latest.files.find(f=>f.name==="VIctory-Suspect-Launcher.exe");
  const manual=latest.files.find(f=>f.name==="VIctory-Suspect-"+latest.tag+".zip")
    || latest.files.find(f=>f.name==="VIctory-Suspect-Engine-"+latest.tag.slice(1)+".zip");
  if (manual) all("[data-latest-engine]").forEach(a=>a.href=manual.url);
  // Release links must come from the public catalog, never from a planned date.
  for (const [tag,id] of [["v1.0.0-beta","100"]]) {
    const v2=data.releases.find(r=>r.tag===tag);
    if (!v2) continue;
    $("#release-"+id+"-status").textContent=formatDate(v2.published);
    const links=$("#release-"+id+"-links");
    links.replaceChildren(link("Release notes",repo+"/releases/tag/"+tag));
    for (const [name,label] of [["VIctory-Suspect-Launcher.exe","Launcher EXE"],["VIctory-Suspect-Engine-"+tag.slice(1)+".zip","Engine ZIP"],["SHA256SUMS.txt","SHA-256"]]) {
      const file=v2.files.find(f=>f.name===name);
      if (file) links.append(link(label,file.url));
    }
  }
  $(".hero .version").textContent=$("#stable").textContent=latest.tag;
  $("#install-size").textContent=sizeOf(exe.size);
  $("#published").textContent=formatDate(latest.published);
  $("#stars").textContent=data.stars.toLocaleString("en-US");
  $("#downloads-count").textContent=data.downloads.toLocaleString("en-US");
  $("#synced").textContent="File list · "+formatDate(data.updated)+" · "+new Date(data.updated).toISOString().slice(11,16)+" UTC. Asset downloads include automated requests.";
  const list=$("#catalog");
  list.replaceChildren();
  data.releases.forEach((release,index)=>{
    const panel=make("details",null,"bundle");
    const header=make("summary");
    header.append(make("strong",release.tag),make("span",index ? "Previous" : "Latest","tag"),make("span",formatDate(release.published),"date"),$(".release summary svg").cloneNode(true));
    panel.open=!index;
    panel.append(header);
    release.files.sort((a,b)=>fileInfo(a.name)[0]-fileInfo(b.name)[0]).forEach(file=>panel.append(fileRow(file)));
    panel.append(link("Read "+release.tag+" release notes ↗",repo+"/releases/tag/"+release.tag,"under"));
    list.append(panel);
  });
  const status=make("p",null,"fine");
  status.id="copy-status";
  status.setAttribute("role","status");
  list.append(status);
}
fetch("catalog.json",{cache:"no-cache"}).then(response=>{
  if (!response.ok) throw new Error("Missing snapshot");
  return response.json();
}).then(showCatalog).catch(()=>{
  $("#synced").textContent="Release details are temporarily unavailable. Open GitHub for current downloads and checksums.";
});

for (const image of [shot, large]) {
  image.addEventListener("load",()=>{
    if (!prefersLess.matches) image.animate([{opacity:.42,transform:"scale(.99)"},{opacity:1,transform:"scale(1)"}],{duration:240,easing:"ease-out"});
  });
}
