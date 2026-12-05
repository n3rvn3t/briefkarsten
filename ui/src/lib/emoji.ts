// Emoji-Auswahl im Editor: feste Gruppen und die zuletzt benutzten Emojis.

export interface EmojiGroup { id: string; label: string; icon: string; items: string[] }

const split = (s: string) => Array.from(new Intl.Segmenter("de", { granularity: "grapheme" }).segment(s), (x) => x.segment).filter((x) => x.trim());

export const EMOJI_GROUPS: EmojiGroup[] = [
  { id: "smileys", label: "Smileys", icon: "😀", items: split("😀😃😄😁😆😅😂🤣😊😇🙂🙃😉😌😍🥰😘😗😋😛😜🤪😎🤩🥳😏😒😞😔😟😕🙁😣😖😫😩🥺😢😭😤😠😡🤯😳🥵🥶😱😨😰😓🤗🤔🤭🤫🤥😶😐😑😬🙄😯😦😮😲🥱😴🤤😪😵🤐🥴🤢🤮🤧😷🤒🤕🤑🤠😈👻💀🤖🎃") },
  { id: "gesten", label: "Gesten und Menschen", icon: "👍", items: split("👍👎👌🤌✌️🤞🤟🤘🤙👈👉👆👇☝️✋🤚🖐️🖖👋🤝👏🙌👐🤲🙏✍️💪🦾👀🧠👶🧒👦👧🧑👨👩🧓👴👵🙋🙇🤦🤷💁🙆🙅🧑‍💻🧑‍🍳🧑‍🎓🧑‍🔧🧑‍⚕️🧑‍🏫👮🕵️🎅🧙") },
  { id: "herzen", label: "Herzen und Symbole", icon: "❤️", items: split("❤️🧡💛💚💙💜🖤🤍🤎💔❣️💕💞💓💗💖💘💝✅☑️✔️❌❎➕➖❗❓‼️⁉️⚠️🚫⛔💯🔥⭐🌟✨💫💥💤💬💭🔔🔕📢🆗🆕🆓🔝➡️⬅️⬆️⬇️🔄🔁") },
  { id: "feiern", label: "Feiern und Aktivitäten", icon: "🎉", items: split("🎉🎊🎈🎂🎁🎄🎆🎇🧨🏆🥇🥈🥉🏅⚽🏀🏈⚾🎾🏐🏓🏸🥊🎯🎳🎮🎲🧩🎨🎭🎬🎤🎧🎸🎹🥁🎺🎻🚴🏃🏊⛷️🏄🧘") },
  { id: "essen", label: "Essen und Trinken", icon: "☕", items: split("☕🍵🧃🥤🍺🍻🥂🍷🍸🍹🍾🍎🍐🍊🍋🍌🍉🍇🍓🫐🍒🍑🥭🍍🥥🥝🍅🥑🥦🥕🌽🥔🍞🥐🥨🧀🥚🍳🥓🥩🍗🍔🍟🍕🌭🥪🌮🍝🍜🍣🍦🍰🧁🍪🍫🍬🍿") },
  { id: "natur", label: "Tiere und Natur", icon: "🌻", items: split("🐶🐱🐭🐹🐰🦊🐻🐼🐨🐯🦁🐮🐷🐸🐵🐔🐧🐦🦆🦉🐴🦄🐝🦋🐌🐞🐢🐍🐙🐠🐬🐳🦈🌵🌲🌳🌴🌱🌿🍀🍁🍂🌷🌹🌻🌼🌸💐🌞🌝🌙⭐☀️⛅☁️🌧️⛈️❄️☃️🌈🌊") },
  { id: "reisen", label: "Reisen und Orte", icon: "✈️", items: split("🚗🚕🚙🚌🚎🏎️🚓🚑🚒🚚🚜🛵🚲🛴🚂🚆🚇🚊✈️🛫🛬🚀🛸🚁⛵🚤🛳️⚓🗺️🧭🏔️⛰️🏕️🏖️🏝️🏠🏡🏢🏥🏦🏨🏫⛪🏰🗼🗽🎡🎢⛲🌍🌎🌏") },
  { id: "dinge", label: "Büro und Dinge", icon: "💡", items: split("📎🖇️📌📍✂️🖊️✏️📝📁📂📅📆🗓️📇📈📉📊📋📄📃📑🗂️🗃️🗄️📦📫📬📭📮✉️📧📨📩💌💼🎒👓💻🖥️⌨️🖱️🖨️📱☎️📞🔋🔌💡🔦🕯️🔑🔒🔓🔧🔨⚙️🧰💰💶💳🧾⏰⏳⌛") },
];

export const RECENT_KEY = "briefkarsten.emoji.recent";
export const RECENT_MAX = 24;

/** Emoji nach vorn in die Liste der zuletzt benutzten, ohne Doppelte. */
export function pushRecent(list: string[], emoji: string, max = RECENT_MAX): string[] {
  return [emoji, ...list.filter((e) => e !== emoji)].slice(0, max);
}

export function loadRecent(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string").slice(0, RECENT_MAX) : [];
  } catch {
    return [];
  }
}

export function saveRecent(list: string[]) {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(list));
  } catch {
    // Speicher voll oder gesperrt: dann eben ohne Verlauf.
  }
}
