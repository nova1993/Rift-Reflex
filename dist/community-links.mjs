import {LANGUAGES,mountMenuLanguage} from './menu-i18n.mjs';
const footer = document.querySelector('#menu footer');
const tray = document.createElement('nav');
tray.className = 'community-links';
tray.setAttribute('aria-label', 'Community and language');
tray.innerHTML = `
  <a class="community-button coffee-link" data-community="coffee" aria-disabled="true" tabindex="-1" title="Support link coming soon">Buy me a coffee :)</a>
  <a class="community-button discord-link" data-community="discord" aria-label="Join our Discord" aria-disabled="true" tabindex="-1" title="Discord invite coming soon">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M19.7 5.1a18 18 0 0 0-4.4-1.4l-.6 1.2a16 16 0 0 0-5.4 0l-.6-1.2a18 18 0 0 0-4.4 1.4C1.5 9.2.8 13.2 1.2 17.2a18 18 0 0 0 5.4 2.7l1.1-1.8-1.7-.8.4-.3c3.5 1.6 7.7 1.6 11.2 0l.4.3-1.7.8 1.1 1.8a18 18 0 0 0 5.4-2.7c.5-4.6-.8-8.6-3.1-12.1ZM8.4 14.9c-1 0-1.8-1-1.8-2.1s.8-2.1 1.8-2.1 1.8 1 1.8 2.1-.8 2.1-1.8 2.1Zm7.2 0c-1 0-1.8-1-1.8-2.1s.8-2.1 1.8-2.1 1.8 1 1.8 2.1-.8 2.1-1.8 2.1Z"/></svg>
  </a>
  <details class="community-language" translate="no" lang="en" dir="ltr">
    <summary class="community-button" aria-label="Language: English">English <svg viewBox="0 0 12 8" aria-hidden="true"><path d="m1 1 5 5 5-5"/></svg></summary>
    <div class="language-popover"><label for="languageSearch">LANGUAGE</label><input id="languageSearch" type="search" placeholder="Search languages" autocomplete="off"><div class="language-list" aria-label="Available languages">${LANGUAGES.map(l=>`<button type="button" data-language="${l.id}" aria-current="false"><span>${l.name}</span><span class="language-check" aria-hidden="true"></span></button>`).join('')}</div><small>Menu & website text only.<br>Champion names, spells and audio stay unchanged.</small></div>
  </details>`;
footer.insertBefore(tray, document.querySelector('#creditsBtn'));
const languages = tray.querySelector('details');
const translation = mountMenuLanguage();
const summary = languages.querySelector('summary');
const search = languages.querySelector('input');
function renderLanguage(){
  summary.firstChild.textContent=translation.current.name+' ';
  summary.setAttribute('aria-label','Language: '+translation.current.name);
  languages.querySelectorAll('[data-language]').forEach(button=>{
    const selected=button.dataset.language===translation.current.id;
    button.setAttribute('aria-current',String(selected));
    button.querySelector('.language-check').textContent=selected?'✓':'';
  });
}
languages.addEventListener('click',event=>{
 const button=event.target.closest('[data-language]');if(!button)return;
 translation.select(button.dataset.language);renderLanguage();languages.open=false;summary.focus();search.value='';languages.querySelectorAll('[data-language]').forEach(item=>{item.hidden=false;});
});
search.addEventListener('input',()=>languages.querySelectorAll('[data-language]').forEach(button=>{button.hidden=!button.textContent.toLowerCase().includes(search.value.trim().toLowerCase());}));
languages.addEventListener('toggle',()=>{if(languages.open)search.focus();});
renderLanguage();
document.addEventListener('pointerdown', event => { if (!languages.contains(event.target)) languages.open = false; });
languages.addEventListener('keydown', event => { if (event.key === 'Escape') { languages.open = false; languages.querySelector('summary').focus(); event.stopPropagation(); } });

// Enable only configured destinations. Never guess a donation account or server.
fetch('community-links.json', {cache: 'no-cache'}).then(response => response.ok ? response.json() : {}).then(links => {
  for (const kind of ['coffee', 'discord']) {
    let url;
    try { url = new URL(links[kind]); } catch { continue; }
    const hosts = kind === 'coffee' ? ['buymeacoffee.com', 'www.buymeacoffee.com', 'ko-fi.com'] : ['discord.gg', 'discord.com'];
    if (url.protocol !== 'https:' || !hosts.includes(url.hostname) || url.username || url.password) continue;
    const link = tray.querySelector(`[data-community="${kind}"]`);
    link.href = url.href;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    link.removeAttribute('aria-disabled');
    link.removeAttribute('tabindex');
    link.title = kind === 'coffee' ? 'Support Reflex Diff' : 'Join the Reflex Diff community';
  }
}).catch(() => {});
