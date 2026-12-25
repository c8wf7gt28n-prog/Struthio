const pw = require('playwright');
(async () => {
  for (const name of ['chromium', 'firefox', 'webkit']) {
    try {
      console.log(name, pw[name].executablePath());
      const browser = await pw[name].launch();
      console.log('  launched', browser.version());
      await browser.close();
    } catch (error) { console.log('  no:', String(error).split('\n')[0]); }
  }
})();
