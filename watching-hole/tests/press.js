"use strict";
const {pathToFileURL}=require("node:url"),{chromium}=require("playwright");
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const sum=async file=>{
  const h=crypto.createHash("sha256");
  for await(const data of fs.createReadStream(file))h.update(data);
  return h.digest("hex");
};
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    for(const which of process.argv[2]?[process.argv[2]]:["256","512"]){
      const errors=[],page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1250,height:890}});
      page.on("pageerror",e=>errors.push(e.message));
      const root=which==="512"?"build/panel-bank/":"build/panel-256/";
      await page.goto(pathToFileURL("build/Panel-Press.html").href);
      await page.locator("#edition").selectOption(which);
      await page.locator("#find").fill("N16-01");
      assert.match(await page.locator("#address").innerText(),/N16-01/);
      await page.locator("#size").selectOption("small");
      const download=async id=>{
        const [item]=await Promise.all([page.waitForEvent("download",{timeout:360000}),page.locator("#"+id).click()]);
        return await item.path();
      };
      const picture=fs.readFileSync(await download("pbm"));
      assert.deepEqual(picture.subarray(0,11),Buffer.from("P4\n416 240\n"));
      const sample=JSON.parse(fs.readFileSync(root+"frames.json")).records[+await page.locator("#pos").inputValue()];
      assert.equal(crypto.createHash("sha256").update(picture.subarray(11)).digest("hex"),sample.small.sha256);
      assert.equal(await sum(await download("index")),await sum(root+"frames.json"));
      await page.locator("#find").fill("N01-01");
      await page.locator("#size").selectOption("full");
      await page.screenshot({path:"build/press-"+which+".png",fullPage:true});
      const bank=await download("export");
      assert.equal(await sum(bank),await sum(root+"frames.bin"));
      assert.deepEqual(errors,[]);
      console.log(which,fs.statSync(bank).size,await sum(bank),"exact binary and index, PBM OK");
      await page.close();
    }
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
