import { APP_NAME } from '../../constant';

import { browserDetect } from '../browserDetect';
import { state } from '../state';

import { default as bn } from '../../locale/bn/messages.json';
import { default as de } from '../../locale/de/messages.json';
import { default as en_GB } from '../../locale/en_GB/messages.json';
import { default as en_US } from '../../locale/en_US/messages.json';
import { default as es } from '../../locale/es/messages.json';
import { default as fil } from '../../locale/fil/messages.json';
import { default as fr } from '../../locale/fr/messages.json';
import { default as gu } from '../../locale/gu/messages.json';
import { default as hi } from '../../locale/hi/messages.json';
import { default as id } from '../../locale/id/messages.json';
import { default as it } from '../../locale/it/messages.json';
import { default as ja } from '../../locale/ja/messages.json';
import { default as ms } from '../../locale/ms/messages.json';
import { default as pt } from '../../locale/pt/messages.json';
import { default as ru } from '../../locale/ru/messages.json';
import { default as uk } from '../../locale/uk/messages.json';
import { default as vi } from '../../locale/vi/messages.json';

const message = {};

message.language = {
  pack: { bn, de, en_GB, en_US, es, fil, fr, gu, hi, id, it, ja, ms, pt, ru, uk, vi }
};

message.language.list = () => {

  const list = [
    { code: 'bn', name: 'বাংলা' },
    { code: 'de', name: 'Deutsch' },
    { code: 'en_GB', name: 'English' },
    { code: 'en_US', name: 'English' },
    { code: 'es', name: 'Español' },
    { code: 'fil', name: 'Filipino' },
    { code: 'fr', name: 'Français' },
    { code: 'gu', name: 'ગુજરાતી' },
    { code: 'hi', name: 'हिंदी' },
    { code: 'id', name: 'Indonesia' },
    { code: 'it', name: 'Italiano' },
    { code: 'ja', name: '日本語' },
    { code: 'ms', name: 'Melayu' },
    { code: 'pt', name: 'Português' },
    { code: 'ru', name: 'Русский' },
    { code: 'uk', name: 'Українська' },
    { code: 'vi', name: 'Tiếng Việt' }
  ];

  list.forEach((item) => {

    if (item.code.indexOf('_') > -1) {
      item.name = `${item.name} — ${(item.code.substring(0, item.code.indexOf('_'))).toUpperCase()} (${item.code.substring(item.code.indexOf('_') + 1, item.code.length)})`;
    } else {
      item.name = `${item.name} — ${(item.code).toUpperCase()}`;
    }

  });

  list.unshift({ name: '—', disabled: true });

  let systemLabel = message.language.pack.en_GB.menuContentLanguageSystem.message;
  try {
    const active = message.language.activeCode();
    if (message.language.pack[active] && message.language.pack[active].menuContentLanguageSystem) {
      systemLabel = message.language.pack[active].menuContentLanguageSystem.message;
    }
  } catch (e) { /* state may not be ready yet */ }

  list.unshift({ code: 'system', name: systemLabel });

  return list;

};

message.language.name = () => message.language.list().map(item => item.name);

message.language.code = () => message.language.list().map(item => item.code);

message.language.systemCode = () => {

  const raw = (navigator.language || navigator.userLanguage || 'en-GB').replace('-', '_');
  const packs = message.language.pack;

  if (raw in packs) {
    return raw;
  }

  const short = raw.split('_')[0].toLowerCase();
  const aliases = {
    en: 'en_GB',
    pt: 'pt',
    zh: 'en_GB'
  };

  if (short in packs) {
    return short;
  }

  if (aliases[short] && aliases[short] in packs) {
    return aliases[short];
  }

  const prefixed = Object.keys(packs).find((code) => code.toLowerCase().startsWith(short + '_'));

  return prefixed || 'en_GB';

};

message.language.activeCode = () => {

  const selected = state.get.current().language || 'system';

  if (selected === 'system') {
    return message.language.systemCode();
  }

  if (selected in message.language.pack) {
    return selected;
  }

  return 'en_GB';

};

message.get = (stringId) => {

  let string;

  const resolve = (packCode) => {

    const pack = message.language.pack[packCode];

    if (pack && stringId in pack && pack[stringId] && pack[stringId].message) {
      return pack[stringId].message;
    }

    if (message.language.pack.en_GB && stringId in message.language.pack.en_GB) {
      return message.language.pack.en_GB[stringId].message;
    }

    return stringId;

  };

  // Prefer in-app language packs (works for Servo web build and browser without extension i18n).
  // state.get is an object with helpers, not a function.
  if (state && state.get && typeof state.get.current === 'function') {
    const current = state.get.current();
    if (current && current.language) {
      string = resolve(message.language.activeCode());
    } else {
      string = resolve(message.language.systemCode());
    }
  } else if (browserDetect().chrome && typeof chrome != 'undefined' && 'i18n' in chrome) {
    string = chrome.i18n.getMessage(stringId) || resolve('en_GB');
  } else if (browserDetect().firefox && typeof browser != 'undefined' && 'i18n' in browser) {
    string = browser.i18n.getMessage(stringId) || resolve('en_GB');
  } else {
    string = resolve(message.language.systemCode());
  }

  if (string && string.indexOf('{appName}') > -1) {
    string = string.replaceAll('{appName}', APP_NAME);
  }

  return string;

};

export { message };
