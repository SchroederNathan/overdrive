// Exercise the server browser with real, short-lived loopback rooms.
import assert from 'node:assert/strict';
import { once, on } from 'node:events';
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, local } from './arena-browser.mjs';

const dir = resolve(process.env.CAPTURE ?? 'target/crosswind/directory');
mkdirSync(dir, {recursive:true});
const { origin, stop } = await local();
const engine = process.argv[2] ?? 'chromium';
const sockets = [];
const errors = [];
let browser, page;
const shot = name => page.screenshot({path:resolve(dir,engine+'-'+name+'.png'),scale:'css',
  mask:[page.locator('#inviteLink:visible')]});
async function advertise(name,mode,protocol) {
  const ws = new WebSocket(origin.replace('http:', 'ws:')+'/coop',{protocols:[protocol],headers:{Origin:origin}});
  sockets.push(ws);
  const signal = AbortSignal.timeout(10000);
  const stream = on(ws,'message',{signal});
  await once(ws,'open',{signal});
  ws.send(JSON.stringify({type:'host',mode,name}));
  for await (const [message] of stream) {
    const data = JSON.parse(message.data);
    assert.notEqual(data.type,'error');
    if (data.type === 'room') return ws;
  }
}
async function layout(width,height,target) {
  await page.setViewportSize({width,height});
  const id = target==='lobby' ? '#lobby' : '#arenaChoice';
  const section = page.locator(id);
  await section.evaluate(el=>{
    el.scrollTop=0;
    return new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
  });
  await shot(target+'-'+width);
  const dims = await section.evaluate(el=>[el.scrollWidth,el.clientWidth,el.scrollHeight,el.clientHeight]);
  assert(dims[0] <= dims[1], target+' overflows horizontally at '+width+'px. fix: shrink the columns');
  if (height>=568) assert(dims[2] <= dims[3]+1, target+' scrolls at '+width+'px. fix: fit the actions on screen');
}
try {
  browser = await launch(engine);
  page = await browser.newPage({viewport:{width:1440,height:900}});
  page.on('pageerror',e=>errors.push(e.message));
  page.setDefaultTimeout(12000);
  const protocol = (await (await fetch(origin)).text()).match(/overslop-v2\.[0-9a-f]{16}/)[0];
  const names = ['Amber Quay','Glasshouse After Dark','Marina','Night Market','Sun Bridge','Zinc Works'];
  for (const [i,name] of names.entries()) await advertise(name,i%2?'free':'teams',protocol);
  const response = await fetch(origin+'/lobbies');
  assert.equal(response.headers.get('cache-control'),'no-store');
  assert.equal((await response.json()).length,6);
  await page.goto(origin+'/?arena');
  const rows = page.locator('.matchRow');
  await rows.first().waitFor({state:'visible'});
  assert.equal(await rows.count(),5);
  const compact = [[393,852],[320,568],[852,393],[640,360]];
  for (const [w,h] of [[1440,900],[1280,768],...compact]) await layout(w,h,'list');
  await page.locator('#nextServers').click();
  assert.equal(await rows.count(),1);
  assert.match(await rows.first().textContent(),/Zinc Works/);
  await page.locator('#prevServers').click();
  await page.locator('#serverMode').selectOption('teams');
  assert.equal(await rows.count(),3);
  await page.locator('#serverSearch').fill('amber');
  assert.equal(await rows.count(),1);
  // Close the room between the last refresh and the player's join.
  const closed = once(sockets[0],'close');
  sockets[0].send(JSON.stringify({type:'leave'}));
  await closed;
  await rows.first().click();
  await page.locator('#matchText').filter({hasText:/That lobby filled up or closed/}).waitFor({state:'visible'});
  await page.locator('#leave').click();
  await page.locator('#resetServers').click();
  await page.waitForFunction(()=>document.querySelectorAll('.matchRow').length===5);
  assert.equal(await page.locator('#serverPager').isVisible(),false);
  await advertise('Tidepool','free',protocol);
  await page.waitForFunction(()=>document.querySelector('#serverCount').textContent==='6 lobbies');
  await page.route('**/lobbies',route=>route.fulfill({status:503}));
  await page.locator('#refreshServers').click();
  await page.getByText('Server list unavailable').waitFor({state:'visible'});
  assert.equal(await rows.count(),0);
  await page.unroute('**/lobbies');
  await page.locator('#refreshServers').click();
  await rows.first().waitFor({state:'visible'});
  await page.locator('#hostTab').click();
  for (const [w,h] of compact) await layout(w,h,'host');
  await page.locator('#hostPublic').click();
  await page.locator('#listedName').waitFor({state:'visible'});
  assert.match(await page.locator('#listedName').textContent(),/^Sun Quay \d{4} +· +#[A-F\d]{6}$/);
  for (const [w,h] of compact) await layout(w,h,'lobby');
  await page.locator('#leave').click();
  await rows.first().waitFor({state:'visible'});
  assert.equal((await (await fetch(origin+'/lobbies')).json()).length,6);
  assert.deepEqual(errors,[]);
  console.log(engine,'verified pagination, filters, a stale join, refresh, offline recovery, responsive layouts and default hosting');
} catch (e) {
  if (page) await shot('failed').catch(()=>{});
  throw e;
} finally {
  for (const ws of sockets) ws.close();
  await browser?.close();
  stop();
}
