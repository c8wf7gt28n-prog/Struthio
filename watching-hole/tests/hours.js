// Exercise the shipped player through its actual controls, with networking off.
const {chromium}=require("playwright"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  const page=await browser.newPage({offline:true,viewport:{width:1290,height:860}});
  const errors=[];
  page.setDefaultTimeout(9000);
  page.on('pageerror',e=>errors.push(String(e)));
  page.on('request',r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
  const val=(k,r=0)=>page.evaluate(([k,r])=>read(k,r),[k,r]);
  const button=t=>page.getByRole('button',{name:t,exact:true}).click();
  const cmd=async c=>{
    const n=await val(5);
    await page.locator('#choices [data-cmd="'+c+'"]').first().click();
    assert.equal(await val(5),n+1,'Step '+c);
  };
  async function sample(name){
    await page.click("#files");await button("Hours · "+name);await button("Continue");
    await page.waitForSelector("#openWeather");assert.equal(await val(99),13);
  }
  try{
    await page.goto(url);await page.waitForSelector('#choices button');
    await sample("The Second Cup");
    for(const c of [740,741,742,743,744])await cmd(c);
    assert(await val(154));assert(await page.isDisabled('#words'));
    assert.equal(await page.locator('#openWeather').count(),0);
    const pos=await val(5);await page.reload();await page.waitForSelector('#choices [data-cmd="746"]');
    assert.equal(await val(5),pos);assert(await val(154));
    for(const c of [746,748,751,740,741,742,743,744,746,748])await cmd(c);
    assert.equal(await val(158),2);assert.equal(await val(165),2);
    await page.click('[data-walk="140"]');assert.equal(await val(0),140);assert.equal(await val(99),13);
    await sample("Salt Orchard");
    await cmd(722);await cmd(723);await cmd(717);
    const t=await val(5);await page.click('#watchShift');
    await page.waitForFunction(n=>read(5)>n+1,t);await page.click('#watchShift');
    assert.equal(await page.innerText('#watchShift'),'Watch a shift');
    for(const c of [715,724,734])await cmd(c);
    const shots=new Set(),turn=await val(5);
    for(let i=-1;i<4;i++){
      await page.click('[data-bearing="'+i+'"]');
      shots.add(await page.evaluate(()=>$('screen').toDataURL()));
    }
    assert.equal(shots.size,5);assert.equal(await val(5),turn);
    await page.click('[data-bearing="-1"]');
    for(let n=0;n<12&&!await val(133,140);n++){
      if(await page.locator('[data-cmd="725"]').count())await cmd(725);
      else await cmd(715);
    }
    assert.equal(await val(133,140),1);
    await cmd(726);assert.equal(await val(141),328);await cmd(721);
    assert.equal(await page.locator('.fieldBook:not(#treeBook):not(#lifeOffer):not(#lifeChoices)').count(),1);
    await page.click('[data-walk="0"]');assert.equal(await val(99),13);
    if((await val(150))===2)await cmd(742);
    if(!await val(152))await cmd(740);
    await cmd(727);await cmd(742);assert.equal(await val(160),4);
    await cmd(743);await cmd(744);await cmd(746);await cmd(748);
    await cmd(730);await cmd(1084);assert.equal(await val(147),1);
    const before=await page.evaluate(()=>[read(4),read(5),api.digest()]);
    await page.click('[data-compare="0"]');
    assert.equal(await page.inputValue('#strataMode'),'wipe');
    assert.equal(await page.inputValue('#strataRoom'),'0');
    assert(await page.isVisible('#strataWipe'));
    await page.keyboard.press("Escape");
    await page.waitForSelector('#popup',{state:"hidden"});
    assert.deepEqual(await page.evaluate(()=>[read(4),read(5),api.digest()]),before);
    await page.click('#openWeather');await page.waitForSelector('#wxDial');
    await page.keyboard.press("Escape");
    await page.waitForSelector('#popup',{state:"hidden"});
    await sample("Salt Orchard");
    for(const c of [722,723,717,715,724,734,715])await cmd(c);
    for(const width of [320,390,800,1290]){
      await page.setViewportSize({width,height:900});
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),'Overflow '+width);
      if(width===390||width===1290){
        await page.evaluate(()=>window.scrollTo(0,0));
        await page.screenshot({path:'build/hour-'+width+'.png',fullPage:true});
      }
    }
    await page.click("#files");
    await page.setInputFiles("#upload","extras/panel-bank/Sixteen-Trees.whs");
    await button("Continue");
    await page.click("#treeBook summary");
    assert.equal(await page.locator("#treeBook option").count(),16);
    assert.match(await page.innerText("#treeBook"),/bring a basket/);
    assert.equal(await val(143),16);
    await page.click("#album");
    const leaf=await page.locator("#albumIndex option").filter({hasText:"Which one?"}).getAttribute("value");
    await page.selectOption("#albumIndex",leaf);
    assert.match(await page.innerText(".albumLeaf"),/Turn left at the pear tree/);
    await page.keyboard.press("Escape");
    await page.waitForSelector('#popup',{state:"hidden"});
    await page.selectOption("#treeBook select","140");
    await page.locator("#treeBook").getByRole("button",{name:/Walk there/}).click();
    assert.equal(await val(0),140);
    assert.equal(await val(133,140),1);
    await cmd(726);
    assert.equal(await val(142),1);
    assert.deepEqual(errors,[]);
    console.log('Hours passed offline. Two starts, repeated visits, shutter on reload, 5 views, shifting time, fruit, notes, work, weather and four widths.');
  }catch(e){
    console.error(errors,String(await page.locator('#choices').innerText()).slice(0,850));
    await page.screenshot({path:'build/hour-error.png',fullPage:true});throw e;
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
