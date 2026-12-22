// Spiellogik des Easteregg-Minispiels. Die Simulation (step) ist von der Zeichnung getrennt,
// damit sie sich ohne Canvas testen lässt.

import { AWARDS, awardsFor, capOf, dayKey, drawCap, loadMeta, nextCap, recordRound, saveMeta, seedOf, type CapId, type Meta } from "./minigame.meta";
import { createSound, snapshot, toneFor } from "./minigame.sound";

export const W = 760;
export const H = 280;
export const GROUND = 236;
const GRAVITY = 2200;
const JUMP = -760;
const SHORT_HOP = -320;
/** Zweiter Sprung in der Luft: etwas schwächer als der erste. */
const DOUBLE_JUMP = -640;
/** Rückstoß nach dem Draufspringen auf einen Gegner. */
const STOMP_BOUNCE = -480;
const PX = 110;
const PW = 24;
const PH = 42;
const HEARTS = 3;
/** Chance, dass eine Brieftaube statt eines Giftbriefs ein Herz abwirft (nur wenn Herzen fehlen). */
export const PIGEON_HEART = 0.2;
/** Brieftauben werfen zwischen diesen x-Positionen ab: früh, damit Zeit zum Ausweichen oder Einsammeln bleibt. */
export const PIGEON_DROP = [430, 670] as const;

export type Kind = "box" | "parcel" | "pickup" | "dog" | "fence" | "senior" | "chaser" | "thief" | "drone" | "monitor" | "bluescreen" | "tux"
  | "rollator" | "pigeon" | "poison" | "heart" | "lava" | "comet" | "car" | "manhole" | "lizard" | "robot" | "laser"
  // Katastrophen ab Stufe 11
  | "quake" | "debris" | "iceblock" | "gift" | "santa" | "cloud" | "scorch" | "hail" | "boulder" | "dust" | "ufo" | "tornado" | "blackhole"
  // Strompinguin (Powerup ab dem Gewitter)
  | "stormtux"
  // Postamt: Ziel der Tour nach Stufe 20
  | "office";
export interface Thing {
  kind: Kind; x: number; y: number; w: number; h: number; done: boolean; vx: number;
  /** Fallgeschwindigkeit (abgeworfener Elektroschrott). */
  vy?: number;
  /** Drohne: wirft ab, sobald sie diese x-Position erreicht. */
  dropAt?: number;
  /** Umgeworfen (draufgesprungen oder mit Postrüstung erwischt): Sekunden seitdem. */
  knocked?: number;
  /** Senior, der sich gleich beschwert und den Rollator wirft, sobald er diese x-Position erreicht. */
  throwAt?: number;
  /** Senior mit rotem Kopf: Sekunden seit Beginn der Beschwerde. */
  angry?: number;
  /** Senior hat seinen Rollator geworfen. */
  thrown?: boolean;
  /** Hund springt den Postboten an, sobald er diese x-Position erreicht. */
  leapAt?: number;
  /** Hund: Absprunggeschwindigkeit (negativ, unterschiedlich hoch) und Fellfarbe (Index in DOG_COATS). */
  leapV?: number;
  /** Sekunden, die der Hund schon vor dem Sprung knurrt. */
  growl?: number;
  coat?: number;
  /** Komet: Fallgeschwindigkeit (gleichmäßig, ohne Schwerkraft). */
  fall?: number;
  /** Komet eingeschlagen (brennender Krater) bzw. Laser am Boden: Sekunden seitdem. */
  impact?: number;
  /** Roboter: Sekunden, die das Auge schon glüht (Aufladen vor dem Schuss). */
  charge?: number;
  /** Roboter hat seinen Laser abgefeuert. */
  fired?: boolean;
  /** Laser: Geschwindigkeit in Bildschirm-Pixeln je Sekunde (fliegt unabhängig vom Boden). */
  bx?: number;
  by?: number;
  /** Laser: Geschwindigkeit des Roboters beim Schuss (Bildschirm-Pixel je Sekunde). Der Schweif
   *  wird relativ zum Roboter gerechnet, damit er am Auge hängt, solange er aus ihm herauskommt. */
  rx?: number;
  /** Laser: zurückgelegte Strecke relativ zum Roboter (für die Länge des Schweifs). */
  flown?: number;
  /** Laser aus dem Ufo: grün statt rot. */
  green?: boolean;
  /** Vom Strompinguin-Blitz getroffen: Sekunden seitdem (verschwindet dann). */
  zapped?: number;
  /** Gewitterwolke: schlägt mit einem Blitz ein, sobald sie diese x-Position erreicht. */
  strikeAt?: number;
}
/** Spielfigur: Briefkarsten (Postbote), Briefkerstin (Postbotin) oder Briefbot (Postroboter). */
export type Hero = "karsten" | "kerstin" | "bot";
/** Jede Figur kann eine Sache besser als die anderen (`perk` steht in der Auswahl). */
export const HEROES: { id: Hero; name: string; title: string; perk: string }[] = [
  { id: "karsten", name: "Briefkarsten", title: "Briefkarsten, der Postbote", perk: "Postrüstung hält 8 statt 5 Sekunden" },
  { id: "kerstin", name: "Briefkerstin", title: "Briefkerstin, die Postbotin", perk: "Bonus schon nach 7 statt 10 Treffern" },
  { id: "bot", name: "Briefbot", title: "Briefbot, der Postroboter", perk: "Giftbriefe wirken nicht" },
];
/** Zahlen einer Runde für die Ergebnisübersicht und die Erfolge. */
export interface Stats {
  boxes: number; parcels: number; gifts: number; bestStreak: number; knocked: number; lizards: number; hits: number;
  /** Was zuletzt ein Herz gekostet hat (am Ende: woran die Runde gescheitert ist). */
  cause?: Kind;
}
export const heroTitle = (h: Hero) => (HEROES.find((x) => x.id === h) ?? HEROES[0]).title;

export interface State {
  phase: "start" | "run" | "pause" | "over";
  hero: Hero;
  t: number;
  speed: number;
  y: number;
  vy: number;
  jumping: boolean;
  /** Doppelsprung in diesem Sprung schon verbraucht. */
  doubled: boolean;
  holding: boolean;
  things: Thing[];
  nextSpawn: number;
  delivered: number;
  /** Eingesammelte Pakete, die noch zum Paketkasten müssen. */
  carrying: number;
  /** Treffer in Folge; ab BONUS_AFTER zählt jede Zustellung doppelt. */
  streak: number;
  hearts: number;
  hurt: number;
  dist: number;
  pops: { x: number; y: number; text: string; t: number }[];
  /** Bildschirmfüllende Einblendung bei der Kristall-Echse (Text und Alter in Sekunden). */
  shout: { text: string; t: number; gold?: boolean } | null;
  stats: Stats;
  /** Godmode war in dieser Runde an: zählt weder für Rekorde noch für Erfolge. */
  cheated?: boolean;
  /** Runde vorbei: Sekunden seitdem (sperrt den Neustart kurz), und ob es ein neuer Rekord war. */
  overFor?: number;
  record?: boolean;
  /** Pause am Postamt: Restzeit in Sekunden, solange steht die Welt still. */
  rest?: number;
  /** Bonus, den es am Postamt gab. */
  officeBonus?: number;
  /** Tagestour: Tag der Strecke (JJJJ-MM-TT). */
  tour?: string;
  /** Tagestour: Zustand des Zufallsgenerators, damit die Strecke für alle gleich ist. */
  seed?: number;
  /** Tagestour: läuft ohne Spieler mit und bestimmt, wann was kommt. So ändert das eigene Spiel nichts an der Strecke. */
  ghost?: State;
  ghostTime?: number;
  /** Nur in der mitlaufenden Strecke: was in diesem Schritt neu dazukam (Kopien im Anfangszustand). */
  spawned?: Thing[];
  isGhost?: boolean;
  /** Gewählte Mütze. */
  cap?: CapId;
  best: number;
  /** Schwierigkeitsstufe, steigt alle LEVEL_SECS Sekunden. */
  level: number;
  /** Einblendung „Stufe n“ (Sekunden seit dem Aufstieg). */
  banner: number;
  /** Restzeit der Postrüstung (Pinguin-Powerup) in Sekunden. */
  shield: number;
  /** Godmode zum Testen (10× G): kein Schaden, kein Sturz in den Gully, kein Rekord. */
  god?: boolean;
  /** Restzeit der Vergiftung (Giftbrief) in Sekunden: kein Doppelsprung, alles schwankt. */
  poison: number;
  /** Spielzeit (s), ab der wieder ein Paketkasten kommen darf (Abstand zum letzten Paket). */
  /** Feste Briefkästen, Pakete und Geschenke dieser Stufe: Spielzeit, ab der sie kommen (aufsteigend). */
  plan?: { at: number; kind: Kind }[];
  /** Stufe, für die der Plan gemacht wurde. */
  planLevel?: number;
  /** Punktestände, bei denen die Kristall-Echse noch je einmal erscheint (aufsteigend). */
  lizards: number[];
  /** In einen Gully gefallen: Sekunden seit dem Sturz (für das Versinken). */
  fell?: number;
  /** Erdbeben: Restzeit des Wackelns in Sekunden. */
  shake?: number;
  /** Vom Tornado erfasst: Restzeit des Wirbelns in Sekunden. */
  swirl?: number;
  /** Strompinguin: Restzeit der Blitzkraft in Sekunden, und Zeit bis zum nächsten Blitz. */
  zap?: number;
  zapCool?: number;
  /** Blitze, die gerade vom Postboten zu einem Gegner zucken. */
  bolts?: { x: number; y: number; t: number }[];
  /** Eingefroren (Eisblock): Restzeit in Sekunden, solange ist kein Sprung möglich. */
  frozen?: number;
  /** Eingesammelte Weihnachtsgeschenke, die noch zum Weihnachtsmann müssen. */
  gifts?: number;
  /** Stufe, auf der die neue Katastrophe schon einmal gezielt geschickt wurde. */
  featured?: number;
}

/** Jede Stufe dauert gleich lang (Sekunden Laufzeit), egal wie viele Punkte es gibt. */
export const LEVEL_SECS = 30;
/** Grundgeschwindigkeit zu Beginn (Pixel je Sekunde); danach wird es stetig schneller. */
export const START_SPEED = 300;
/** Letzte Stufe der Tour. Danach kommt das Postamt, dann geht es endlos weiter. */
export const MAX_LEVEL = 20;
export const isEndless = (level: number) => level > MAX_LEVEL;
/** Wie viele Stufen man schon in der Endlosrunde ist (0 während der Tour). */
const beyond = (level: number) => Math.max(0, level - MAX_LEVEL);
/** Höchste Laufgeschwindigkeit: auf der Tour ab Stufe 12 gleich, in der Endlosrunde mit jeder Stufe
 *  höher. Die Kurve flacht ab, hört aber nie auf zu steigen. */
export const topSpeed = (level: number) => 520 + Math.min(level, 12) * 20 + 340 * (1 - Math.exp(-beyond(level) / 12));
/** Abstände zwischen den Dingen (1 = Stufe 1), in der Endlosrunde mit jeder Stufe enger. */
export const spacing = (level: number) => Math.max(0.5, 1 - (level - 1) * 0.06) * (0.65 + 0.35 * Math.exp(-beyond(level) / 10));
/** So viele Gefahren dürfen gleichzeitig im Bild sein: in der Endlosrunde alle drei Stufen eine mehr. */
export const maxThreats = (level: number) => Math.min(6, MAX_THREATS + Math.floor(beyond(level) / 3));
/** Gewicht der gewöhnlichen Gegner in der Endlosrunde: Alle kommen vor, keiner verdrängt die anderen. */
const ENDLESS_SHARE = 0.6;
/** Postamt nach Stufe 20: Punkte je übrigem Herz und Dauer der Pause davor. */
export const OFFICE_POINTS = 10;
export const OFFICE_SECS = 3.5;
/** So lange nach dem letzten Treffer startet die Leertaste noch keine neue Runde. */
export const RESTART_LOCK = 0.6;
/** Fallgeschwindigkeit beim schnellen Fallen (Pfeil nach unten). */
export const DIVE_SPEED = 1000;
/** So lange bleibt die Einblendung einer neuen Stufe stehen (Sekunden); solange kommt nichts Neues. */
export const BANNER_SECS = 3;
export const bannerShown = (s: State) => s.level > 1 && s.banner < BANNER_SECS;
/** Ab diesen Stufen kommen neue Gegner und Pakete dazu. */
export const UNLOCK = { senior: 2, tux: 2, car: 2, wideFence: 2, manhole: 3, longFence: 4, parcel: 3, thief: 3, chaser: 4, drone: 5, carDrive: 5, pigeon: 6, volcano: 7, lava: 8, comet: 9, robot: 10,
  quake: 11, storm: 12, tornado: 13, thunder: 14, hail: 15, iceblock: 16, sand: 17, ufo: 18, boulder: 19, blackhole: 20 } as const;
/** Gewicht der Kometen in der Auswahl ab Stufe 9 (zum Vergleich: Briefkasten 50, Lava 18). */
export const COMET_WEIGHT = 28;
/** Kometen sind verschieden groß (Durchmesser in Pixeln). */
export const COMET_MIN = 26;
export const COMET_MAX = 70;
/** Breite des brennenden Kraters nach dem Einschlag: fast doppelt so breit wie der Komet. */
export const cometCrater = (size: number) => Math.round(size * 1.75);
/** Krater eines mittelgroßen Kometen (für Tests und Vergleiche). */
export const COMET_CRATER = cometCrater((COMET_MIN + COMET_MAX) / 2);
/** Kampfroboter: so hoch, dass nur der Doppelsprung drüber reicht (ein einfacher Sprung schafft etwa 130 Pixel). */
export const ROBOT_H = 150;
export const ROBOT_W = 64;
/** So lange glüht das Auge, bevor der Laser schießt (Sekunden). */
export const ROBOT_CHARGE = 0.5;
/** Der Roboter stapft mit dieser Geschwindigkeit in Laufrichtung mit, so bleibt er länger im Bild. */
export const ROBOT_WALK = 250;
/** Geschwindigkeit des Laserschusses (Pixel je Sekunde). */
export const LASER_SPEED = 1000;
/** Augenposition relativ zur linken oberen Ecke des Roboters. */
const ROBOT_EYE = { x: 23, y: 25 } as const;
/** Erdspalten (Breite min/max) und wie lange der Boden beim Aufreißen wackelt. */
export const QUAKE_W = [50, 90] as const;
export const QUAKE_SHAKE = 0.8;
/** Sturmtrümmer fliegen entweder hoch (geduckt bleiben, also nicht springen) oder tief (springen). */
export const DEBRIS_HIGH = GROUND - 92;
export const DEBRIS_LOW = GROUND - 24;
/** Gewitter: so lange vor dem Einschlag flackert die Wolke (in Pixeln vor dem Blitzpunkt). */
export const CLOUD_WARN = 160;
/** Breite der Strompfütze nach dem Blitz. */
export const SCORCH_W = 50;
/** Hagel: Körner je Schauer (min/max). */
export const HAIL_COUNT = [2, 4] as const;
/** Weihnachtsgeschenke (nur im Schnee): so viele trägt man höchstens, so viele Punkte gibt jedes beim Weihnachtsmann. */
export const GIFT_MAX = 3;
export const GIFT_POINTS = 3;
/** Weihnachtsmann mit Schlitten und zwei Elfen. */
export const SANTA_W = 96;
export const SANTA_H = 48;
/** So lange friert ein Eisblock den Postboten ein (Sekunden): kein Sprung möglich. */
export const FREEZE_SECS = 2;
/** Breite der Staubwände im Sandsturm (min/max). */
export const DUST_W = [900, 1300] as const;
/** Ufo: so lange leuchtet es grün, bevor der Strahl kommt (Sekunden). */
export const UFO_CHARGE = 0.6;
/** Ufo schwebt mit dieser Geschwindigkeit über den Bildschirm (Pixel je Sekunde). */
export const UFO_DRIFT = 160;
/** Tornado: so hoch wie der Kampfroboter. Wer hineinläuft, wird ohne Schaden weit hochgewirbelt. */
export const TORNADO_H = 150;
export const TORNADO_LIFT = -1150;
/** So lange dreht sich danach das Bild (Sekunden). */
export const TORNADO_SWIRL = 1.8;
/** Schwarzes Loch: Schwerkraft-Faktor, solange es im Bild ist, und seine Driftgeschwindigkeit. */
export const BLACKHOLE_GRAVITY = 0.4;
export const BLACKHOLE_DRIFT = 70;
/** Nach einem Treffer so lange unverwundbar (Sekunden), die Figur blinkt solange. */
export const HURT_SECS = 3;
/** So lange schützt die Postrüstung. */
export const SHIELD_SECS = 5;
/** Strompinguin: so lange zucken Blitze aus dem Postboten, so weit reichen sie, so oft kommt einer. */
export const ZAP_SECS = 10;
export const ZAP_RANGE = 320;
export const ZAP_EVERY = 0.2;
/** Gegner, die der Blitz trifft. Umfallen wie beim Draufspringen oder verschwinden ganz. */
const ZAP_KNOCK: Kind[] = ["dog", "senior", "chaser", "thief"];
const ZAP_GONE: Kind[] = ["robot", "drone", "ufo", "pigeon", "rollator"];
/** Neue Katastrophe ab Stufe 11: kommt auf ihrer eigenen Stufe gleich als Erstes und danach öfter. */
export const FEATURED: Record<number, Kind> = {
  11: "quake", 12: "debris", 13: "tornado", 14: "cloud", 15: "hail", 16: "iceblock", 17: "dust", 18: "ufo", 19: "boulder", 20: "blackhole",
};
const FEATURED_BOOST = 4;
/** Katastrophe, die auf dieser Stufe im Mittelpunkt steht. In der Endlosrunde reihum. */
export const featuredKind = (level: number): Kind | undefined =>
  isEndless(level) ? FEATURED[UNLOCK.quake + ((beyond(level) - 1) % 10)] : FEATURED[level];
/** Katastrophen ab Stufe 11 bleiben nur zwei Stufen über ihre eigene hinaus im Spiel, damit
 *  sich nicht alles stapelt: Auf Stufe 20 kommen also Schwarzes Loch, Geröll und Ufos. */
export const DISASTER_SPAN = 3;
const DISASTER_FROM: Partial<Record<Kind, number>> = {
  quake: 11, debris: 12, tornado: 13, cloud: 14, hail: 15, iceblock: 16, dust: 17, ufo: 18, boulder: 19, blackhole: 20,
};
/** Gegner kommen auf ihrer ersten Stufe am häufigsten (mal INTRO_BOOST) und danach je Stufe
 *  seltener (mal ENEMY_FADE), aber nie seltener als ENEMY_FLOOR ihres Grundgewichts. */
export const INTRO_BOOST = 1.5;
export const ENEMY_FADE = 0.8;
export const ENEMY_FLOOR = 0.3;
export const ENEMY_FROM: Partial<Record<Kind, number>> = {
  dog: 1, fence: 1, senior: 2, car: 2, manhole: 3, thief: 3, chaser: 4, drone: 5, pigeon: 6, lava: 8, comet: 9, robot: 10,
};
/** Faktor für das Gewicht eines Gegners auf Stufe `level`, der ab Stufe `from` vorkommt. */
export const enemyShare = (level: number, from: number) =>
  level === from ? (from > 1 ? INTRO_BOOST : 1) : Math.max(ENEMY_FLOOR, ENEMY_FADE ** (level - from));
const HARMLESS: Kind[] = ["box", "pickup", "parcel", "gift", "santa", "tux", "stormtux", "lizard", "heart", "dust", "office"];
/** Kommt nicht, solange ein Schwarzes Loch im Bild ist. */
const HOLE_FREE: Kind[] = ["robot", "tornado", "ufo", "drone", "comet", "hail", "cloud", "senior"];
/** Höchstens so viele Gefahren gleichzeitig im Bild (ab Stufe 11); sonst wartet der nächste Spawn. */
export const MAX_THREATS = 3;
/** So lange vor seinem Auftauchen warnt ein Ausrufezeichen vor dem Verfolger. */
export const CHASER_WARN = 0.9;
/** Treffer in Folge, ab denen jede Zustellung doppelt zählt. */
export const BONUS_AFTER = 10;
/** Anteil der Senioren, die sich beschweren und den Rollator werfen. */
export const SENIOR_THROW = 0.33;
/** So lange schimpft ein Senior, bevor der Rollator fliegt. */
export const SENIOR_FUME = 0.3;
/** So lange wirkt ein Giftbrief. */
export const POISON_SECS = 5;
/** Anteil der Hunde, die den Postboten anspringen: 10 % je Stufe, höchstens 75 %. */
export const dogJumpChance = (level: number) => Math.min(0.75, 0.1 * level);
/** So lange knurrt ein Hund im Laufen, bevor er springt (Sekunden). */
export const DOG_GROWL = 0.5;
/** Eigene, schwächere Schwerkraft für Hundesprünge: langsamer und flacher als der Postbote. */
export const DOG_GRAVITY = 1150;
/** Absprunggeschwindigkeit der Hunde (min/max); ergibt etwa 35 bis 75 px Sprunghöhe. */
export const DOG_LEAP = [280, 410] as const;
/** Hund im Sprung: so schnell (Pixel je Sekunde) hechtet er dem Postboten entgegen. */
export const DOG_LUNGE = 150;
/** Ab Stufe UNLOCK.carDrive fährt dieser Anteil der Autos entgegen, unterschiedlich schnell. */
export const CAR_DRIVE = 0.5;
export const CAR_SPEED = [60, 200] as const;
/** So viele Briefe nehmen Dieb und Verfolger bei einem Treffer mit (dazu ein Herz). */
export const ROB = 5;
/** Punktabzug, wenn Dieb oder Verfolger die getragenen Pakete klauen. */
export const ROB_PARCELS = 10;
/** Zaunbreiten als Vielfaches eines einfachen Zauns (16 px), je nach Stufe. */
export const fenceWidths = (level: number) =>
  level >= UNLOCK.longFence ? [1, 2, 3, 5] : level >= UNLOCK.wideFence ? [1, 2, 3] : [1];
/** Breite offener Gullis (min/max): zwei- bis dreimal so breit wie früher (34 px). */
export const MANHOLE_W = [68, 102] as const;
/** Geparkte Autos: Kleinwagen, Limousine, Transporter. */
export const CAR_SIZES = [{ w: 56, h: 28 }, { w: 74, h: 34 }, { w: 90, h: 46 }] as const;
export const CAR_COLORS = ["#d13438", "#0f6cbd", "#2e8b57", "#f2c200", "#e8e8e8", "#3a3a3a", "#8a8f98", "#e07020"];
/** Punktebereiche, in denen die Kristall-Echse je einmal an zufälliger Stelle auftaucht. */
export const LIZARD_WINDOWS: readonly [number, number][] = [[50, 60], [100, 110], [150, 160], [200, 220], [250, 270], [300, 350], [400, 500]];
/** Sprüche, wenn man die Kristall-Echse erwischt (zufällig einer). */
/** Kleiner Hinweis, wenn die Kristall-Echse auftaucht (rote Serifenschrift, ohne Band). */
export const LIZARD_HERE = "Crystal Lizard!";
/** So lange steht die große Einblendung bei der Kristall-Echse (Sekunden). */
export const SHOUT_SECS = 2.6;
export const LIZARD_SAYINGS = ["git gud", "praise the sun!", "you died!", "arise tarnished!"];
/** Sekunden zwischen einem Paket und dem nächsten Paketkasten: mindestens/höchstens. */
/** Feste Mengen je Stufe, damit der Rekord fair ist: so viele Briefkästen, ab Stufe UNLOCK.parcel
 *  dazu Pakete mit Paketkästen und im Schnee Geschenke mit dem Weihnachtsmann. Nur Reihenfolge und
 *  Abstände sind zufällig. */
export const BOXES_PER_LEVEL = 12;
export const PARCEL_ROUND: Kind[] = ["pickup", "pickup", "parcel", "pickup", "pickup", "parcel"];
export const GIFT_ROUND: Kind[] = ["gift", "gift", "santa", "gift", "gift", "santa"];
/** Dinge, die nur nach Plan kommen, nicht zufällig. */
const PLANNED: Kind[] = ["box", "pickup", "parcel", "gift", "santa"];

/** Was auf Stufe `level` fest eingeplant ist, in der Reihenfolge des Auftauchens (ohne Zeiten). */
export function levelItems(level: number): Kind[] {
  const groups: Kind[][] = [Array(BOXES_PER_LEVEL).fill("box")];
  if (level >= UNLOCK.parcel) groups.push(PARCEL_ROUND);
  if (skyWeather(level) === "snow") groups.push(GIFT_ROUND);
  // Jede Gruppe gleichmäßig über die Stufe verteilen, Reihenfolge innerhalb der Gruppe bleibt.
  return groups.flatMap((g) => g.map((kind, i) => ({ kind, f: (i + 0.5) / g.length + (groups.indexOf(g) * 0.013) })))
    .sort((a, b) => a.f - b.f).map((x) => x.kind);
}

/** Plan für die aktuelle Stufe: Zeitpunkte gleichmäßig verteilt, leicht zufällig verschoben. */
function makePlan(s: State, rnd: () => number) {
  const items = levelItems(s.level);
  const start = (s.level - 1) * LEVEL_SECS + (s.level > 1 ? BANNER_SECS : 0) + 0.5, end = s.level * LEVEL_SECS - 3;
  const step = (end - start) / items.length;
  const fresh = items.map((kind, i) => ({ kind, at: start + (i + 0.2 + rnd() * 0.6) * step }));
  // Was von der letzten Stufe noch nicht kam, kommt zuerst.
  s.plan = [...(s.plan ?? []), ...fresh];
  s.planLevel = s.level;
}
/** So viele Pakete kann der Postbote gleichzeitig tragen. */
export const PARCEL_MAX = 3;
/** Höhen der Briefkästen (Oberkante über dem Boden) für einfachen Sprung. */
export const BOX_HEIGHTS = [60, 84, 106, 128];
/** So hoch, dass nur der Doppelsprung reicht (einfacher Sprung endet knapp darunter). */
export const BOX_DOUBLE = 200;
const BOX_DOUBLE_SHARE = 0.18;
/** So viele Pixel vor dem Wurf erscheint über dem Senior ein Ausrufezeichen. */
export const SENIOR_WARN = 160;
/** Gegner, die beim Draufspringen umfallen. */
const ENEMIES: Kind[] = ["dog", "senior", "chaser", "thief"];

export const levelFor = (seconds: number) => 1 + Math.floor(seconds / LEVEL_SECS);

export function newState(best = 0, hero: Hero = "karsten"): State {
  return {
    phase: "start", hero, t: 0, speed: START_SPEED + 18, y: GROUND - PH, vy: 0, jumping: false, doubled: false, holding: false,
    things: [], nextSpawn: 300, delivered: 0, carrying: 0, streak: 0, hearts: HEARTS, hurt: 0, dist: 0, pops: [], best,
    level: 1, banner: 9, shield: 0, poison: 0,
    shout: null,
    stats: { boxes: 0, parcels: 0, gifts: 0, bestStreak: 0, knocked: 0, lizards: 0, hits: 0 },
    lizards: LIZARD_WINDOWS.map(([a, b]) => a + Math.floor(Math.random() * (b - a + 1))),
  };
}

/** Nächste Zufallszahl der Tagestour (mulberry32), der Zustand steht in `s.seed`. */
function seeded(s: State): number {
  s.seed = ((s.seed ?? 0) + 0x6d2b79f5) | 0;
  let t = Math.imul(s.seed ^ (s.seed >>> 15), 1 | s.seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

/** Neue Runde der Tagestour: Am selben Tag bekommen alle dieselbe Strecke. */
export function newTour(day: string, best = 0, hero: Hero = "karsten"): State {
  const s = newState(best, hero);
  s.tour = day;
  s.seed = seedOf(day);
  s.lizards = LIZARD_WINDOWS.map(([a, b]) => a + Math.floor(seeded(s) * (b - a + 1)));
  s.ghost = { ...newState(0), phase: "run", god: true, isGhost: true, lizards: [], seed: seedOf(day + "/strecke") };
  s.ghostTime = 0;
  return s;
}

/** Tagestour: lässt die Strecke in festen Schritten mitlaufen und übernimmt, was neu dazukommt. */
function followTour(s: State, dt: number) {
  const g = s.ghost!;
  s.ghostTime = (s.ghostTime ?? 0) + dt;
  while (s.ghostTime >= 1 / 60) {
    s.ghostTime -= 1 / 60;
    g.spawned = [];
    step(g, 1 / 60, () => seeded(g));
    for (const th of g.spawned) { s.things.push(th); announce(s, th); }
  }
  s.plan = g.plan;
  s.planLevel = g.planLevel;
}

export const player = (s: State) => ({ x: PX, y: s.y, w: PW, h: PH });

const hit = (a: { x: number; y: number; w: number; h: number }, b: { x: number; y: number; w: number; h: number }) =>
  a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;

export function jump(s: State) {
  if (s.phase !== "run" || s.rest) return;
  // Eingefroren: kein Sprung.
  if (s.frozen) return;
  if (!s.jumping) { s.vy = JUMP; s.jumping = true; }
  // Vergiftet: kein Doppelsprung.
  else if (!s.doubled && s.poison <= 0) { s.vy = Math.min(s.vy, DOUBLE_JUMP); s.doubled = true; }
  s.holding = true;
}

/** Schnell fallen: bringt die Figur sofort Richtung Boden. */
export function dive(s: State) {
  if (s.phase !== "run" || !s.jumping || s.rest) return;
  s.holding = false;
  s.vy = Math.max(s.vy, DIVE_SPEED);
}

/** Treffer in Folge bis zum Bonus: Briefkerstin braucht weniger. */
export const bonusAfter = (s: State) => (s.hero === "kerstin" ? 7 : BONUS_AFTER);
/** Dauer der Postrüstung: bei Briefkarsten länger. */
export const shieldSecs = (s: State) => (s.hero === "karsten" ? 8 : SHIELD_SECS);

/** Bonus aktiv: jede Zustellung zählt doppelt. */
export const bonusActive = (s: State) => s.streak >= bonusAfter(s);

export function release(s: State) {
  s.holding = false;
  if (s.vy < SHORT_HOP) s.vy = SHORT_HOP;
}

/** Gewichte der Dinge, die auf Stufe `level` erscheinen können. */
export function spawnTable(level: number): [Kind, number][] {
  const t: [Kind, number][] = [["dog", 30], ["fence", 20]];
  if (level >= UNLOCK.senior) t.push(["senior", 24]);
  if (level >= UNLOCK.car) t.push(["car", 18]);
  if (level >= UNLOCK.manhole) t.push(["manhole", 10]);
  if (level >= UNLOCK.chaser) t.push(["chaser", 8 + Math.min(level, MAX_LEVEL)]);
  if (level >= UNLOCK.thief) t.push(["thief", 8 + Math.min(level, MAX_LEVEL)]);
  if (level >= UNLOCK.drone) t.push(["drone", 6 + Math.min(level, MAX_LEVEL) * 2]);
  if (level >= UNLOCK.tux) t.push(["tux", 5]);
  if (level >= UNLOCK.pigeon) t.push(["pigeon", 4 + Math.min(level, MAX_LEVEL)]);
  if (level >= UNLOCK.lava) t.push(["lava", 18]);
  if (level >= UNLOCK.comet) t.push(["comet", COMET_WEIGHT]);
  if (level >= UNLOCK.robot) t.push(["robot", 14]);
  if (level >= UNLOCK.quake) t.push(["quake", 16]);
  if (level >= UNLOCK.storm) t.push(["debris", 18]);
  if (level >= UNLOCK.iceblock) t.push(["iceblock", 14]);
  if (level >= UNLOCK.thunder) t.push(["cloud", 12]);
  if (level >= UNLOCK.hail) t.push(["hail", 10]);
  if (level >= UNLOCK.boulder) t.push(["boulder", 16]);
  if (level >= UNLOCK.sand) t.push(["dust", 6]);
  if (level >= UNLOCK.ufo) t.push(["ufo", 10]);
  // Tornados eher selten: Sie werfen einen weit aus dem Rhythmus.
  if (level >= UNLOCK.tornado) t.push(["tornado", 5]);
  if (level >= UNLOCK.blackhole) t.push(["blackhole", 5]);
  if (level >= UNLOCK.thunder) t.push(["stormtux", 5]);
  const f = featuredKind(level);
  // Endlosrunde: alle Gegner und Katastrophen zugleich, eine davon steht jeweils im Mittelpunkt.
  if (isEndless(level)) return t.map(([k, w]) => [k, w * (k === f ? 2 : ENEMY_FROM[k] === undefined ? 1 : ENDLESS_SHARE)]);
  return t
    .filter(([k]) => { const from = DISASTER_FROM[k]; return from === undefined || level - from < DISASTER_SPAN; })
    .map(([k, w]) => {
      if (k === f) return [k, w * (k === "tornado" ? 2 : FEATURED_BOOST)];
      const from = ENEMY_FROM[k];
      return [k, from === undefined ? w : w * enemyShare(level, from)];
    });
}

function pick(level: number, r: number): Kind {
  const t = spawnTable(level);
  let x = r * t.reduce((n, [, w]) => n + w, 0);
  for (const [k, w] of t) if ((x -= w) < 0) return k;
  return t[t.length - 1][0];
}

/** Gefahren, die gerade im Bild sind oder gleich hereinkommen. */
export const threats = (s: State) =>
  s.things.filter((th) => !th.done && th.knocked === undefined && !HARMLESS.includes(th.kind) && th.x < W + 60 && th.x + th.w > 0).length;

function spawn(s: State, rnd: () => number) {
  // Fest eingeplante Briefkästen, Pakete und Geschenke haben Vorrang.
  const due = s.plan?.length && s.plan[0].at <= s.t;
  // Ab Stufe 11: Sind schon genug Gefahren unterwegs, kommt erst etwas später Neues.
  if (!due && s.level >= UNLOCK.quake && threats(s) >= maxThreats(s.level)) { s.nextSpawn = 60; return; }
  let kind = due ? s.plan!.shift()!.kind : pick(s.level, rnd());
  // Nach der Einblendung kommt die neue Katastrophe sofort einmal, damit man sie auch sieht.
  const star = featuredKind(s.level);
  if (!due && star && s.featured !== s.level) { kind = star; s.featured = s.level; }
  // Nur ein Schwarzes Loch zur Zeit. Solange es im Bild ist, springt man sehr hoch und muss
  // unter dem Loch flach bleiben: dann keine Gegner, die einen hohen Sprung oder Doppelsprung verlangen.
  const hole = s.things.some((th) => th.kind === "blackhole");
  if (hole && (kind === "blackhole" || HOLE_FREE.includes(kind))) { s.nextSpawn = 40; return; }
  const x = W + 20;
  let thing: Thing;
  switch (kind) {
    case "box": {
      // Briefkasten auf einem Pfahl in verschiedenen Höhen: niedrig (kleiner Hüpfer) bis hoch
      // (voller Sprung). Ab Stufe 2 hängen manche so hoch, dass nur der Doppelsprung reicht.
      const r = rnd();
      const tall = s.level >= 2 ? BOX_DOUBLE_SHARE : 0;
      const lift = r < tall ? BOX_DOUBLE : BOX_HEIGHTS[Math.floor(((r - tall) / (1 - tall)) * BOX_HEIGHTS.length) % BOX_HEIGHTS.length];
      thing = { kind, x, y: GROUND - lift, w: 30, h: 22, done: false, vx: 0 };
      break;
    }
    case "parcel":
      // Paketkasten: breiter, steht auf dem Boden. Hineinlaufen gibt alle getragenen Pakete ab
      // (je 2 Punkte). Wer mit Paketen daran vorbeispringt, hat ihn verpasst.
      thing = { kind, x, y: GROUND - 46, w: 38, h: 46, done: false, vx: 0 };
      break;
    case "pickup":
      // Herumliegendes Paket: mal am Boden, mal nur mit Sprung erreichbar.
      thing = { kind, x, y: rnd() < 0.6 ? GROUND - 18 : GROUND - 96, w: 22, h: 18, done: false, vx: 0 };
      break;
    case "dog":
      thing = { kind, x, y: GROUND - 22, w: 34, h: 22, done: false, vx: 40 + rnd() * 50 };
      thing.coat = Math.floor(rnd() * DOG_COATS.length) % DOG_COATS.length;
      if (rnd() < dogJumpChance(s.level)) {
        // Mal ein kleiner Hüpfer, mal ein etwas höherer Satz.
        const v = DOG_LEAP[0] + rnd() * (DOG_LEAP[1] - DOG_LEAP[0]);
        thing.leapV = -v;
        // Abgesprungen wird in der rechten Bildhälfte: Knurren beginnt so weit rechts,
        // dass der Hund nach dem Knurren im Laufen noch vor der Bildmitte abhebt.
        thing.leapAt = Math.min(W - 20, W / 2 + (s.speed + thing.vx) * DOG_GROWL + rnd() * W * 0.25);
      }
      break;
    case "senior":
      // Langsam mit Rollator unterwegs, breit: früh abspringen. Jeder dritte beschwert sich
      // unterwegs (roter Kopf) und wirft dem Postboten den Rollator entgegen.
      thing = { kind, x, y: GROUND - 40, w: 44, h: 40, done: false, vx: -25 };
      if (rnd() < SENIOR_THROW) thing.throwAt = PX + 380 + rnd() * 160;
      break;
    case "chaser": {
      // Kommt von hinten und überholt; rechtzeitig hochspringen oder draufspringen. Startet weiter
      // links außerhalb, damit vorher ein Ausrufezeichen über dem Postboten warnen kann.
      const rel = 150 + Math.min(s.level, MAX_LEVEL) * 10;
      thing = { kind, x: -26 - rel * CHASER_WARN, y: GROUND - 40, w: 26, h: 40, done: false, vx: -(s.speed + rel) };
      break;
    }
    case "thief":
      // Rennt entgegen und klaut bei Berührung Post und ein Herz. Kommt von vorn, daher ohne Warnung.
      thing = { kind, x, y: GROUND - 38, w: 24, h: 38, done: false, vx: 140 + Math.min(s.level, MAX_LEVEL) * 15 };
      break;
    case "drone":
      // Fliegt hoch über allem und wirft vor dem Postboten Elektroschrott ab.
      thing = { kind, x, y: 26, w: 40, h: 16, done: false, vx: -40, dropAt: PX + 300 + rnd() * 220 };
      break;
    case "pigeon":
      // Brieftaube: fliegt über allem und lässt weit vor dem Postboten einen Giftbrief (oder ein Herz) fallen.
      thing = { kind, x, y: 34 + rnd() * 26, w: 30, h: 18, done: false, vx: -70, dropAt: PIGEON_DROP[0] + rnd() * (PIGEON_DROP[1] - PIGEON_DROP[0]) };
      break;
    case "lava": {
      // Lavagrube im Boden: drüberspringen. Wer hineintritt, verbrennt sich und wird hochgeschleudert.
      const w = 46 + rnd() * 34;
      thing = { kind, x, y: GROUND, w, h: H - GROUND, done: false, vx: 0 };
      break;
    }
    case "comet": {
      // Brennender Komet aus dem All: schlägt vor dem Postboten ein, eine Markierung am Boden warnt.
      const h = Math.round(COMET_MIN + rnd() * (COMET_MAX - COMET_MIN));
      const fall = 250 + rnd() * 60;
      const vx = 110;
      const target = PX + 140 + rnd() * 320;
      const y = -40;
      const secs = (GROUND - h - y) / fall;
      thing = { kind, x: target + (s.speed + vx) * secs, y, w: h, h, done: false, vx, fall };
      break;
    }
    case "stormtux":
      // Strompinguin: blau, mal am Boden, mal nur mit Sprung erreichbar.
      thing = { kind, x, y: rnd() < 0.5 ? GROUND - 30 : GROUND - 110, w: 24, h: 28, done: false, vx: 0 };
      break;
    case "tux":
      // Pinguin-Powerup: mal am Boden, mal nur mit Sprung erreichbar.
      thing = { kind, x, y: rnd() < 0.5 ? GROUND - 30 : GROUND - 110, w: 24, h: 28, done: false, vx: 0 };
      break;
    case "car": {
      // Geparktes Auto: drüberspringen oder aufs Dach hüpfen.
      const size = CAR_SIZES[Math.floor(rnd() * CAR_SIZES.length) % CAR_SIZES.length];
      thing = { kind, x, y: GROUND - size.h, w: size.w, h: size.h, done: false, vx: 0 };
      thing.coat = Math.floor(rnd() * CAR_COLORS.length) % CAR_COLORS.length;
      // In späteren Stufen fährt ein Teil der Autos entgegen, mal gemächlich, mal flott.
      if (s.level >= UNLOCK.carDrive && rnd() < CAR_DRIVE) thing.vx = CAR_SPEED[0] + rnd() * (CAR_SPEED[1] - CAR_SPEED[0]);
      break;
    }
    case "robot":
      // Kampfroboter: stapft mit, lädt sein Auge auf und schießt einmal mit dem Laser.
      thing = { kind, x, y: GROUND - ROBOT_H, w: ROBOT_W, h: ROBOT_H, done: false, vx: -ROBOT_WALK };
      break;
    case "quake":
      // Erdbeben: Der Boden wackelt und reißt auf. Die Spalte wie eine Lavagrube überspringen.
      thing = { kind, x, y: GROUND, w: QUAKE_W[0] + rnd() * (QUAKE_W[1] - QUAKE_W[0]), h: H - GROUND, done: false, vx: 0 };
      break;
    case "debris": {
      // Sturm: Trümmer fliegen entgegen, entweder hoch (unten bleiben) oder tief (springen).
      const high = rnd() < 0.45;
      thing = { kind, x, y: high ? DEBRIS_HIGH : DEBRIS_LOW, w: 26, h: 18, done: false, vx: 240 };
      thing.coat = Math.floor(rnd() * 3) % 3;
      break;
    }
    case "gift":
      // Weihnachtsgeschenk: mal am Boden, mal nur mit Sprung erreichbar.
      thing = { kind, x, y: rnd() < 0.5 ? GROUND - 20 : GROUND - 100, w: 20, h: 20, done: false, vx: 0 };
      thing.coat = Math.floor(rnd() * GIFT_COLORS.length) % GIFT_COLORS.length;
      break;
    case "santa":
      // Weihnachtsmann im Schlitten mit zwei Elfen: hineinlaufen gibt alle Geschenke ab.
      thing = { kind, x, y: GROUND - SANTA_H, w: SANTA_W, h: SANTA_H, done: false, vx: 0 };
      break;
    case "iceblock": {
      // Eisblock schlittert heran: wer hineinläuft, friert ein und kann kurz nicht springen.
      const d = 30 + rnd() * 12;
      thing = { kind, x, y: GROUND - d, w: d, h: d, done: false, vx: 120 };
      break;
    }
    case "cloud":
      // Gewitterwolke: zieht langsam heran, flackert und schlägt dann mit einem Blitz ein.
      thing = { kind, x, y: 18, w: 90, h: 36, done: false, vx: -(s.speed - 220), strikeAt: PX + 150 + rnd() * 250 };
      break;
    case "hail": {
      // Hagelschauer: mehrere Körner, deren Schatten am Boden zeigen, wo sie einschlagen.
      const n = HAIL_COUNT[0] + Math.floor(rnd() * (HAIL_COUNT[1] - HAIL_COUNT[0] + 1));
      const stones: Thing[] = [];
      for (let i = 0; i < n; i++) {
        const size = 10 + rnd() * 6;
        const fall = 330 + rnd() * 120;
        const y = -20 - rnd() * 120;
        const target = PX + 60 + rnd() * 420;
        const secs = (GROUND - size - y) / fall;
        stones.push({ kind, x: target + s.speed * secs, y, w: size, h: size, done: false, vx: 0, fall });
      }
      thing = stones.pop()!;
      s.things.push(...stones);
      s.spawned?.push(...stones.map((x) => ({ ...x })));
      break;
    }
    case "boulder": {
      // Felslawine: Felsbrocken rollen heran.
      const d = 36 + rnd() * 20;
      thing = { kind, x, y: GROUND - d, w: d, h: d, done: false, vx: 160 };
      break;
    }
    case "dust":
      // Sandsturm: Eine Staubwand zieht durchs Bild und nimmt die Sicht. Tut selbst nicht weh.
      // Breit und langsamer als der Boden: Die Sicht bleibt eine ganze Weile weg.
      thing = { kind, x, y: 0, w: DUST_W[0] + rnd() * (DUST_W[1] - DUST_W[0]), h: GROUND, done: false, vx: -200 };
      break;
    case "ufo":
      // Ufo: schwebt langsam herüber, leuchtet grün auf und schießt einen Strahl.
      thing = { kind, x, y: 40, w: 60, h: 22, done: false, vx: -(s.speed - UFO_DRIFT) };
      break;
    case "tornado":
      // Tornado: so hoch, dass nur der Doppelsprung reicht.
      thing = { kind, x, y: GROUND - TORNADO_H, w: 60, h: TORNADO_H, done: false, vx: 90 };
      break;
    case "blackhole":
      // Schwarzes Loch am Himmel: driftet langsam vorbei, solange ist die Schwerkraft schwächer.
      thing = { kind, x, y: 30, w: 46, h: 46, done: false, vx: -(s.speed - BLACKHOLE_DRIFT) };
      break;
    case "manhole":
      // Offener Gullideckel: wer hineinfällt, hat sofort Feierabend.
      thing = { kind, x, y: GROUND, w: MANHOLE_W[0] + rnd() * (MANHOLE_W[1] - MANHOLE_W[0]), h: H - GROUND, done: false, vx: 0 };
      break;
    default: {
      const widths = fenceWidths(s.level);
      const n = widths[Math.floor(rnd() * widths.length) % widths.length];
      thing = { kind: "fence", x, y: GROUND - 30, w: 16 * n, h: 30, done: false, vx: 0 };
    }
  }
  s.things.push(thing);
  s.spawned?.push({ ...thing });
  announce(s, thing);
  // Höhere Stufe: dichter. Nach einem Verfolger kurz Luft lassen.
  // Auf den Stufen 11 bis 20 nicht noch dichter: Die Katastrophen machen es schwer genug.
  // Pakete und Briefkästen brauchen auf den ersten Paketstufen weniger Platz, sonst kämen dort
  // kaum noch Gegner.
  const early = !due ? 1 : s.level === UNLOCK.parcel || s.level === UNLOCK.chaser ? 0.6 : s.level === UNLOCK.drone ? 0.8 : 1;
  const dense = spacing(s.level) * early;
  const extra: Partial<Record<Kind, number>> = { chaser: 260, robot: 320, tornado: 300, ufo: 200, hail: 120, cloud: 120 };
  const gap = (220 + rnd() * 260) * dense + (extra[kind] ?? 0);
  s.nextSpawn = gap * (s.speed / 260);
}

/** Was beim Auftauchen sofort zu sehen ist: Wackeln beim Erdbeben, Hinweis beim Schwarzen Loch. */
function announce(s: State, th: Thing) {
  if (th.kind === "quake") {
    s.shake = QUAKE_SHAKE;
    s.pops.push({ x: W - 160, y: 70, text: "Erdbeben!", t: 0 });
  } else if (th.kind === "blackhole") s.pops.push({ x: W - 180, y: 90, text: "Schwerkraft lässt nach!", t: 0 });
}

/** Postamt erreicht: Bonus je übrigem Herz, die Welt hält kurz an, danach beginnt die Endlosrunde. */
function arrive(s: State, office: Thing) {
  office.done = true;
  s.things = [office];
  // In der mitlaufenden Strecke der Tagestour gibt es keine Pause, sonst liefe sie auseinander.
  if (s.isGhost) { s.banner = 0; return; }
  s.officeBonus = Math.max(0, s.hearts) * OFFICE_POINTS;
  s.delivered += s.officeBonus;
  s.rest = OFFICE_SECS;
  s.frozen = 0;
  s.poison = 0;
  s.holding = false;
}

/** Rückt das Spiel um dt Sekunden vor. */
export function step(s: State, dt: number, rnd: () => number = Math.random) {
  for (const p of s.pops) p.t += dt;
  s.pops = s.pops.filter((p) => p.t < 0.9);
  if (s.shout && (s.shout.t += dt) >= SHOUT_SECS) s.shout = null;
  if (s.phase === "over") s.overFor = (s.overFor ?? 0) + dt;
  if (s.phase !== "run") return;
  if (s.god && !s.isGhost) s.cheated = true;
  if (s.rest) {
    // Am Postamt: Die Figur landet, sonst steht alles still.
    s.rest = Math.max(0, s.rest - dt);
    s.vy += GRAVITY * dt;
    s.y = Math.min(GROUND - PH, s.y + s.vy * dt);
    if (s.y >= GROUND - PH) { s.vy = 0; s.jumping = false; s.doubled = false; }
    if (!s.rest) s.banner = 0;
    return;
  }
  s.t += dt;
  s.banner += dt;
  levelUp(s);
  if (s.ghost) followTour(s, dt);
  else if (s.planLevel !== s.level) makePlan(s, rnd);
  s.speed = Math.min(topSpeed(s.level), START_SPEED + s.t * 4 + s.level * 18);
  const dx = s.speed * dt;
  s.dist += dx;

  const prevBottom = s.y + PH;
  // Schwarzes Loch im Bild: schwächere Schwerkraft, alles schwebt länger.
  const pull = s.things.some((th) => th.kind === "blackhole" && th.x < W && th.x + th.w > 0) ? BLACKHOLE_GRAVITY : 1;
  // Mit dem Mittel aus alter und neuer Geschwindigkeit ist der Sprung bei jeder Bildrate gleich hoch.
  s.y += s.vy * dt + 0.5 * GRAVITY * pull * dt * dt;
  s.vy += GRAVITY * pull * dt;
  // Bei schwacher Schwerkraft stößt man oben an den Bildrand, statt aus dem Bild zu schweben.
  if (pull < 1 && s.y < 0) { s.y = 0; s.vy = Math.max(s.vy, 0); }
  if (s.y >= GROUND - PH) { s.y = GROUND - PH; s.vy = 0; s.jumping = false; s.doubled = false; }
  if (s.hurt > 0) s.hurt -= dt;
  if (s.shield > 0) s.shield = Math.max(0, s.shield - dt);
  if (s.poison > 0) s.poison = Math.max(0, s.poison - dt);
  if (s.shake) s.shake = Math.max(0, s.shake - dt);
  if (s.swirl) s.swirl = Math.max(0, s.swirl - dt);
  if (s.frozen) s.frozen = Math.max(0, s.frozen - dt);
  if (s.bolts) s.bolts = s.bolts.filter((b) => (b.t += dt) < 0.25);
  if (s.zap) {
    s.zap = Math.max(0, s.zap - dt);
    s.zapCool = (s.zapCool ?? 0) - dt;
    if (s.zap > 0 && s.zapCool <= 0) zapNearest(s);
  }

  s.nextSpawn -= dx;
  // Während der Stufen-Einblendung kommt nichts Neues dazu.
  const office = s.things.find((th) => th.kind === "office" && !th.done);
  if (!s.ghost && s.nextSpawn <= 0 && !bannerShown(s) && !office) spawn(s, rnd);
  // Kristall-Echse: je Punktebereich einmal, sobald der ausgeloste Punktestand erreicht ist.
  if (s.lizards.length && s.delivered >= s.lizards[0]) {
    while (s.lizards.length && s.delivered >= s.lizards[0]) s.lizards.shift();
    s.things.push({ kind: "lizard", x: W + 20, y: GROUND - 20, w: 42, h: 20, done: false, vx: 360 + rnd() * 100 });
    s.pops.push({ x: W - 170, y: GROUND - 50, text: LIZARD_HERE, t: 0 });
  }

  if (office && office.x - dx + office.w / 2 <= PX + PW / 2) {
    office.x -= dx;
    arrive(s, office);
    return;
  }

  const me = player(s);
  const dropped: Thing[] = [];
  for (const th of s.things) {
    if (th.knocked !== undefined) th.knocked += dt;
    th.x -= dx + th.vx * dt;
    if (th.zapped !== undefined) { th.zapped += dt; continue; }
    if (th.kind === "laser") {
      // Am Boden: Brandstelle zieht mit dem Boden vorbei.
      if (th.impact !== undefined) { th.impact += dt; continue; }
      // Im Flug: Bildschirmkoordinaten, unabhängig vom Boden.
      th.x += dx + th.bx! * dt;
      th.y += th.by! * dt;
      th.flown = (th.flown ?? 0) + Math.hypot(th.bx! - (th.rx ?? 0), th.by!) * dt;
      if (hit(me, { x: th.x - 3, y: th.y - 3, w: 6, h: 6 })) {
        th.done = true;
        th.impact = 0;
        damage(s, PX, s.y - 8, th.green ? "Ufo-Strahl!" : "Laser!", th.green ? "ufo" : "laser");
      } else if (th.y >= GROUND) {
        th.y = GROUND;
        th.done = true;
        th.impact = 0;
      }
      continue;
    }
    if ((th.kind === "robot" || th.kind === "ufo") && !th.fired) {
      const ufo = th.kind === "ufo";
      if (th.charge === undefined && th.x + th.w <= W - 10) th.charge = 0;
      else if (th.charge !== undefined) {
        th.charge += dt;
        if (th.charge >= (ufo ? UFO_CHARGE : ROBOT_CHARGE)) {
          // Schuss aus dem Auge (beim Ufo von unten) auf die Stelle, an der der Postbote gerade steht.
          th.fired = true;
          const ex = th.x + (ufo ? th.w / 2 : ROBOT_EYE.x), ey = th.y + (ufo ? th.h : ROBOT_EYE.y);
          const tx = PX + PW / 2, ty = GROUND;
          const len = Math.hypot(tx - ex, ty - ey) || 1;
          dropped.push({ kind: "laser", x: ex, y: ey, w: 6, h: 6, done: false, vx: 0, green: ufo || undefined,
            bx: ((tx - ex) / len) * LASER_SPEED, by: ((ty - ey) / len) * LASER_SPEED, rx: -(s.speed + th.vx) });
        }
      }
    }
    // Ufo, Staubwand und Wolke selbst tun nicht weh; Schwarzes Loch nur bei Berührung.
    if (th.kind === "ufo" || th.kind === "dust" || th.kind === "office") continue;
    if (th.kind === "cloud") {
      if (!th.done && th.x + th.w / 2 <= th.strikeAt!) {
        // Blitz: schlägt senkrecht unter der Wolke ein und hinterlässt eine Strompfütze.
        th.done = true;
        const cx = th.x + th.w / 2;
        const feet = PX + PW / 2;
        if (!s.jumping && Math.abs(cx - feet) < SCORCH_W / 2) damage(s, PX, s.y - 8, "Blitz!", "cloud");
        dropped.push({ kind: "scorch", x: cx - SCORCH_W / 2, y: GROUND, w: SCORCH_W, h: H - GROUND, done: false, vx: 0, impact: 0, by: th.y + th.h });
      }
      continue;
    }
    if (th.kind === "hail") {
      if (th.impact !== undefined) { th.impact += dt; continue; }
      th.y += th.fall! * dt;
      if (!th.done && hit(me, th)) { th.done = true; th.impact = 0; damage(s, PX, s.y - 8, "Hagel!", "hail"); continue; }
      if (th.y >= GROUND - th.h) { th.y = GROUND - th.h; th.impact = 0; th.done = true; }
      continue;
    }
    if (th.kind === "blackhole") {
      if (!th.done && hit(me, { x: th.x + 8, y: th.y + 8, w: th.w - 16, h: th.h - 16 })) {
        th.done = true;
        damage(s, PX, s.y - 8, "Spaghettifiziert!", "blackhole");
      }
      continue;
    }
    if (th.kind === "scorch") th.impact = (th.impact ?? 0) + dt;
    if (th.kind === "iceblock" && th.impact !== undefined) { th.impact += dt; continue; }
    if (th.kind === "comet") {
      if (th.impact !== undefined) {
        // Brennender Krater: wie die Lavagrube drüberspringen, sonst verbrennt man sich.
        th.impact += dt;
        const feet = PX + PW / 2;
        if (!th.done && !s.jumping && th.x + 4 < feet && th.x + th.w - 4 > feet) {
          th.done = true;
          s.vy = JUMP * 0.85;
          s.jumping = true;
          s.doubled = true;
          damage(s, PX, s.y - 8, "Verbrannt!", "comet");
        }
        continue;
      }
      th.y += th.fall! * dt;
      if (hit(me, { x: th.x + 3, y: th.y + 3, w: th.w - 6, h: th.h - 6 }) && !th.done) {
        th.done = true;
        damage(s, PX, s.y - 8, "Komet!", "comet");
      }
      if (th.y >= GROUND - th.h) {
        // Einschlag: bleibt als brennender Krater liegen, zieht mit dem Boden vorbei und
        // muss übersprungen werden.
        const crater = cometCrater(th.w);
        th.x += th.w / 2 - crater / 2;
        th.w = crater;
        th.y = GROUND - th.h;
        th.impact = 0;
        th.vx = 0;
        th.done = false;
      }
      continue;
    }
    if (th.vy !== undefined && th.kind !== "dog") {
      th.vy += GRAVITY * 0.6 * dt;
      th.y = Math.min(GROUND - th.h, th.y + th.vy * dt);
    }
    if (th.kind === "drone") {
      if (!th.done && th.dropAt !== undefined && th.x <= th.dropAt) {
        th.done = true;
        const blue = rnd() < 0.5;
        dropped.push({ kind: blue ? "bluescreen" : "monitor", x: th.x + 6, y: th.y + th.h, w: 30, h: 24, done: false, vx: 0, vy: 0 });
      }
      continue;
    }
    if (th.kind === "pigeon") {
      if (!th.done && th.dropAt !== undefined && th.x <= th.dropAt) {
        th.done = true;
        const heart = s.hearts < HEARTS && rnd() < PIGEON_HEART;
        dropped.push({ kind: heart ? "heart" : "poison", x: th.x + 6, y: th.y + th.h, w: 20, h: 14, done: false, vx: 0, vy: 0 });
      }
      continue;
    }
    if (th.kind === "senior" && th.throwAt !== undefined && !th.done && th.knocked === undefined && !th.thrown) {
      if (th.angry === undefined && th.x <= th.throwAt) {
        th.angry = 0;
        s.pops.push({ x: th.x + 14, y: th.y - 10, text: "Unverschämtheit!", t: 0 });
      } else if (th.angry !== undefined) {
        th.angry += dt;
        if (th.angry >= SENIOR_FUME) {
          th.thrown = true;
          dropped.push({ kind: "rollator", x: th.x, y: th.y + 10, w: 20, h: 24, done: false, vx: 150 + Math.min(s.level, MAX_LEVEL) * 10, vy: -520 });
        }
      }
    }
    if (th.kind === "dog" && th.knocked === undefined) {
      if (th.leapAt !== undefined && th.vy === undefined && th.growl === undefined && th.x <= th.leapAt) {
        // Im Laufen knurren, dann springen.
        th.growl = 0;
        s.pops.push({ x: th.x - 4, y: th.y - 12, text: "Grrr!", t: 0 });
      }
      if (th.growl !== undefined && th.vy === undefined && th.leapAt !== undefined) {
        th.growl += dt;
        // Im Bogen auf den Postboten zu, nicht senkrecht nach oben.
        if (th.growl >= DOG_GROWL) { th.vy = th.leapV ?? -DOG_LEAP[1]; th.vx = DOG_LUNGE; }
      }
      if (th.vy !== undefined) {
        th.vy += DOG_GRAVITY * dt;
        th.y = Math.min(GROUND - th.h, th.y + th.vy * dt);
        if (th.y >= GROUND - th.h && th.vy > 0) { th.vy = undefined; th.leapAt = undefined; th.vx = 60; }
      }
    }
    if (th.done) continue;
    if (th.kind === "iceblock") {
      if (hit(me, { x: th.x + 3, y: th.y + 3, w: th.w - 6, h: th.h - 3 })) {
        th.done = true;
        th.impact = 0;
        if (s.vy > 0 && prevBottom <= th.y + 10) {
          // Von oben draufgesprungen: zerbricht, kein Einfrieren.
          s.vy = STOMP_BOUNCE; s.jumping = true; s.doubled = false;
          s.pops.push({ x: PX, y: s.y - 8, text: "+Hopp!", t: 0 });
        } else if (s.shield > 0) {
          s.pops.push({ x: PX, y: s.y - 8, text: "+Abgeprallt!", t: 0 });
        } else {
          // Kein Herz weg, aber 2 Sekunden eingefroren (auch im Godmode, damit man es testen kann).
          s.frozen = FREEZE_SECS;
          s.holding = false;
          if (s.vy < 0) s.vy = 0;
          s.pops.push({ x: PX, y: s.y - 8, text: "Eingefroren!", t: 0 });
        }
      }
      continue;
    }
    if (th.kind === "tornado") {
      // Kein Schaden: Der Tornado packt den Postboten und wirbelt ihn weit nach oben.
      if (hit(me, { x: th.x + 10, y: th.y, w: th.w - 20, h: th.h })) {
        th.done = true;
        s.vy = TORNADO_LIFT;
        s.jumping = true;
        s.doubled = false;
        s.swirl = TORNADO_SWIRL;
        s.pops.push({ x: PX, y: Math.max(40, s.y - 8), text: "+Huiii!", t: 0 });
      }
      continue;
    }
    if (th.kind === "lizard") {
      if (hit(me, th)) {
        th.done = true;
        s.stats.lizards++;
        const say = LIZARD_SAYINGS[Math.floor(rnd() * LIZARD_SAYINGS.length) % LIZARD_SAYINGS.length];
        s.shout = { text: say, t: 0 };
      }
      continue;
    }
    if (th.kind === "manhole") {
      // Füße über dem Loch und am Boden: hineingefallen, sofort vorbei (auch mit Postrüstung).
      const feet = PX + PW / 2;
      if (!s.god && !s.jumping && th.x + 4 < feet && th.x + th.w - 4 > feet) {
        th.done = true;
        s.fell = 0;
        s.hearts = 0;
        s.stats.hits++;
        s.stats.cause = "manhole";
        finish(s);
        s.pops.push({ x: PX, y: s.y - 8, text: "In den Gully gefallen!", t: 0 });
      }
      continue;
    }
    if (th.kind === "lava" || th.kind === "quake" || th.kind === "scorch") {
      // Nur wer am Boden steht und mit den Füßen über der Grube ist, fällt hinein.
      const feet = PX + PW / 2;
      if (!s.jumping && th.x + 6 < feet && th.x + th.w - 6 > feet) {
        th.done = true;
        s.vy = JUMP * 0.85;
        s.jumping = true;
        s.doubled = true;
        damage(s, PX, s.y - 8, th.kind === "lava" ? "Heiß!" : th.kind === "quake" ? "Erdspalte!" : "Stromschlag!", th.kind);
      }
      continue;
    }
    if (th.kind === "heart") {
      if (hit(me, th)) {
        th.done = true;
        s.hearts = Math.min(HEARTS, s.hearts + 1);
        s.pops.push({ x: PX, y: s.y - 8, text: "+1 ♥", t: 0 });
      }
      continue;
    }
    if (th.kind === "poison") {
      if (hit(me, th)) {
        th.done = true;
        if (s.hero === "bot") { s.pops.push({ x: PX, y: s.y - 8, text: "+Virenscanner!", t: 0 }); continue; }
        s.poison = POISON_SECS;
        s.doubled = true;
        s.pops.push({ x: PX, y: s.y - 8, text: "Vergiftet!", t: 0 });
      }
      continue;
    }
    if (th.kind === "stormtux") {
      if (hit(me, th)) {
        th.done = true;
        s.zap = ZAP_SECS;
        s.zapCool = 0;
        s.pops.push({ x: PX, y: s.y - 8, text: "+Blitzkraft!", t: 0 });
      }
      continue;
    }
    if (th.kind === "tux") {
      if (hit(me, th)) {
        th.done = true;
        s.shield = shieldSecs(s);
        s.pops.push({ x: PX, y: s.y - 8, text: "+Postrüstung!", t: 0 });
      }
      continue;
    }
    if (th.kind === "gift") {
      if (hit(me, th) && (s.gifts ?? 0) < GIFT_MAX) {
        th.done = true;
        s.gifts = (s.gifts ?? 0) + 1;
        s.pops.push({ x: th.x, y: th.y - 6, text: "+Geschenk eingesammelt", t: 0 });
      }
      continue;
    }
    if (th.kind === "santa") {
      const n = s.gifts ?? 0;
      if (n > 0 && hit(me, th)) {
        th.done = true;
        const pts = n * GIFT_POINTS * (bonusActive(s) ? 2 : 1);
        s.gifts = 0;
        s.delivered += pts;
        s.stats.gifts += n;
        addStreak(s);
        s.pops.push({ x: th.x, y: th.y - 6, text: `+${pts} Ho ho ho!`, t: 0 });
      } else if (th.x + th.w < PX) th.done = true;
      continue;
    }
    if (th.kind === "pickup") {
      if (hit(me, th) && s.carrying < PARCEL_MAX) {
        th.done = true;
        s.carrying++;
        s.pops.push({ x: th.x, y: th.y - 6, text: "+Paket eingesammelt", t: 0 });
      }
      continue;
    }
    if (th.kind === "parcel" && s.carrying === 0) {
      // Nichts dabei: der Kasten ist nur Kulisse.
      if (th.x + th.w < PX) th.done = true;
      continue;
    }
    if (th.kind === "box" || th.kind === "parcel") {
      if (hit(me, th)) {
        th.done = true;
        const bonus = bonusActive(s);
        const count = th.kind === "parcel" ? s.carrying : 0;
        const n = (th.kind === "parcel" ? 2 * count : 1) * (bonus ? 2 : 1);
        if (th.kind === "parcel") s.carrying = 0;
        s.delivered += n;
        if (th.kind === "parcel") s.stats.parcels += count; else s.stats.boxes++;
        addStreak(s);
        s.pops.push({ x: th.x, y: th.y - 6, text: `+${n}` + (bonus ? " Bonus" : th.kind === "parcel" ? (count > 1 ? " Pakete" : " Paket") : ""), t: 0 });
        if (s.streak === bonusAfter(s)) s.pops.push({ x: PX, y: s.y - 30, text: "+Bonus: doppelte Punkte!", t: 0 });
      } else if (th.x + th.w < PX) {
        // Verpasst: kostet kein Herz, beendet aber die Serie (und damit den Bonus).
        th.done = true;
        breakStreak(s);
        s.pops.push({ x: th.x + 10, y: th.y - 6, text: "verpasst", t: 0 });
      }
    } else if (th.kind === "chaser" && th.x > PX + PW + 40) {
      // Überholt, ohne zu erwischen.
      th.done = true;
    } else if (hit(me, { x: th.x + 3, y: th.y + 3, w: th.w - 6, h: th.h - 3 })) {
      th.done = true;
      // Von oben draufgesprungen: kein Schaden, Gegner fallen um, der Postbote federt ab.
      const stomp = s.vy > 0 && prevBottom <= th.y + 10;
      if (stomp) {
        s.vy = STOMP_BOUNCE;
        s.jumping = true;
        s.doubled = false;
      }
      if (stomp || s.shield > 0 || s.god) {
        if (ENEMIES.includes(th.kind)) { th.knocked = 0; th.vx = 0; s.stats.knocked++; }
        s.pops.push({ x: PX, y: s.y - 8, text: ENEMIES.includes(th.kind) ? "+Umgehauen!" : stomp ? "+Hopp!" : "+Abgeprallt!", t: 0 });
      } else if (th.kind === "thief" || th.kind === "chaser") {
        // Dieb und Verfolger: Getragene Pakete sind weg (10 Punkte Abzug), sonst Briefe; dazu ein Herz.
        const parcels = s.carrying > 0;
        const lost = Math.min(parcels ? ROB_PARCELS : ROB, s.delivered);
        s.delivered -= lost;
        s.carrying = 0;
        const what = parcels ? "Pakete geklaut!" : th.kind === "thief" ? "Geklaut!" : "Erwischt!";
        damage(s, PX, s.y - 8, lost ? `${what} −${lost}` : parcels ? what : th.kind === "thief" ? "Nichts zu holen!" : "Erwischt!", th.kind);
      } else {
        damage(s, PX, s.y - 8, OUCH[th.kind] ?? "Autsch", th.kind);
      }
    }
  }
  s.things.push(...dropped);
  // Fallende Kometen starten weit rechts außerhalb und schweben erst ins Bild; sie dürfen dort
  // nicht gleich wieder aussortiert werden (deshalb kam früher nie einer an).
  s.things = s.things.filter((th) => (th.kind === "chaser" && !th.done ? true : th.x + th.w > -20)
    && (th.x < W + 120 || ((th.kind === "comet" || th.kind === "hail") && th.impact === undefined))
    && !(th.kind === "hail" && (th.impact ?? 0) > 0.4)
    && !((th.zapped ?? 0) > 0.35));
}

/** Pixel je Meter für die Entfernungsanzeige. */
const PX_PER_M = 10;
/** Nächster Paketkasten und nächster Weihnachtsmann dieser Stufe: Entfernung in Metern. */
export function nextDrops(s: State): { kind: "parcel" | "santa"; m: number; carrying: boolean }[] {
  const out: { kind: "parcel" | "santa"; m: number; carrying: boolean }[] = [];
  for (const kind of ["parcel", "santa"] as const) {
    const carrying = kind === "parcel" ? s.carrying > 0 : (s.gifts ?? 0) > 0;
    const th = s.things.find((t) => t.kind === kind && !t.done && t.x + t.w > PX);
    let px: number | undefined;
    if (th) px = th.x - PX;
    else {
      const p = s.plan?.find((x) => x.kind === kind && x.at < s.level * LEVEL_SECS);
      if (p) px = Math.max(0, p.at - s.t) * s.speed + (W + 20 - PX);
    }
    if (px !== undefined) out.push({ kind, m: Math.max(0, Math.round(px / PX_PER_M)), carrying });
  }
  return out;
}

/** Kommt gleich ein Verfolger von hinten? Dann warnt ein Ausrufezeichen über dem Postboten. */
/** Senior, der gleich wirft: von SENIOR_WARN Pixeln vor dem Wurfpunkt bis zum Wurf. */
export const seniorWarning = (th: Thing) =>
  th.kind === "senior" && th.throwAt !== undefined && !th.thrown && !th.done && th.knocked === undefined && th.x <= th.throwAt + SENIOR_WARN;

function drawAlert(ctx: CanvasRenderingContext2D, x: number, y: number, t: number) {
  const bob = Math.sin(t * 14) * 2;
  ctx.fillStyle = "#d13438";
  ctx.beginPath(); ctx.arc(x, y + bob, 9, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 13px system-ui, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText("!", x, y + 5 + bob);
}

export const chaserComing = (s: State) => s.things.some((th) => th.kind === "chaser" && !th.done && th.x + th.w < 0);

/** Strompinguin: Blitz auf den nächsten Gegner in Reichweite (auch hinter dem Postboten). */
function zapNearest(s: State) {
  const cx = PX + PW / 2;
  let best: Thing | undefined;
  for (const th of s.things) {
    if (th.done || th.knocked !== undefined || th.zapped !== undefined) continue;
    if (!ZAP_KNOCK.includes(th.kind) && !ZAP_GONE.includes(th.kind)) continue;
    const mx = th.x + th.w / 2;
    if (th.x + th.w < 0 || th.x > W || Math.abs(mx - cx) > ZAP_RANGE) continue;
    if (!best || Math.abs(mx - cx) < Math.abs(best.x + best.w / 2 - cx)) best = th;
  }
  if (!best) return;
  s.zapCool = ZAP_EVERY;
  (s.bolts ??= []).push({ x: best.x + best.w / 2, y: best.y + Math.min(best.h / 2, 30), t: 0 });
  if (ZAP_KNOCK.includes(best.kind)) { s.stats.knocked++; best.done = true; best.knocked = 0; best.vx = 0; }
  else { best.done = true; best.zapped = 0; best.fired = true; }
  s.pops.push({ x: best.x, y: best.y - 8, text: "+Zack!", t: 0 });
}

function addStreak(s: State) {
  s.streak++;
  s.stats.bestStreak = Math.max(s.stats.bestStreak, s.streak);
}

function breakStreak(s: State) {
  if (bonusActive(s)) s.pops.push({ x: PX, y: s.y - 30, text: "Bonus vorbei", t: 0 });
  s.streak = 0;
}

const OUCH: Partial<Record<Kind, string>> = {
  dog: "Wuff!", senior: "Na hören Sie mal!", chaser: "Erwischt!", rollator: "Rollator!",
  monitor: "Update fehlgeschlagen!", bluescreen: "Bluescreen!", car: "Blech!", fence: "Autsch, Zaun!", robot: "Blechkoloss!",
  debris: "Sturmtrümmer!", boulder: "Steinschlag!",
};

function levelUp(s: State) {
  const lv = levelFor(s.t);
  if (lv <= s.level) return;
  s.level = lv;
  s.banner = 0;
  // Tour geschafft: Erst kommt das Postamt, die Einblendung folgt nach der Pause dort.
  if (lv === MAX_LEVEL + 1) {
    s.banner = BANNER_SECS;
    s.things.push({ kind: "office", x: W + 20, y: GROUND - 120, w: 170, h: 120, done: false, vx: 0 });
  }
}

function damage(s: State, x: number, y: number, text: string, cause: Kind) {
  if (s.shield > 0 || s.god) return;
  s.pops.push({ x, y, text, t: 0 });
  if (s.hurt > 0) return;
  breakStreak(s);
  s.hearts--;
  s.hurt = HURT_SECS;
  s.stats.hits++;
  s.stats.cause = cause;
  if (s.hearts <= 0) finish(s);
}

/** Runde beenden und den Rekord merken, außer der Godmode war an. */
export function finish(s: State) {
  s.phase = "over";
  s.overFor = 0;
  s.record = !s.cheated && s.delivered > s.best;
  if (s.record) s.best = s.delivered;
}

// ---------- Zeichnen ----------

/** Wo schlägt der Komet ein? (Für die Warnmarkierung am Boden.) */
export function cometTarget(s: State, th: Thing): number {
  const secs = Math.max(0, (GROUND - th.h - th.y) / (th.fall ?? 1));
  return th.x - (s.speed + th.vx) * secs;
}

export interface Palette { accent: string; text: string; pane: string; muted: string }
export interface Game {
  press(): void; release(): void; togglePause(): void; destroy(): void;
  /** Anhalten, falls gerade gespielt wird (Fensterwechsel). */
  pause(): void;
  /** Schnell fallen. */
  dive(): void;
  /** Läuft oder pausiert gerade eine Runde? */
  busy(): boolean;
  /** Schalter auf dem Start- und Endbildschirm. */
  act(id: ChipId): void;
  /** Figur wechseln (nur vor dem Start und nach Spielende). */
  switchHero(dir?: number): void;
  /** Klick auf eine Figur der Auswahl (Spielkoordinaten); true, wenn getroffen. */
  pick(x: number, y: number): boolean;
  /** Godmode an oder aus; gilt auch für neue Runden. Liefert den neuen Zustand. */
  toggleGod(): boolean;
}

/** Wie oft G hintereinander gedrückt werden muss, und die längste Pause zwischen zwei Drücken (ms). */
export const GOD_TAPS = 10;
const GOD_GAP = 1500;

/** Zählt Tastendrücke; liefert true beim GOD_TAPS-ten Druck in Folge (ohne zu lange Pause). */
export function tapCounter(n = GOD_TAPS, gap = GOD_GAP) {
  let count = 0, last = -Infinity;
  return (now: number): boolean => {
    count = now - last <= gap ? count + 1 : 1;
    last = now;
    if (count < n) return false;
    count = 0;
    return true;
  };
}

/** Auswahl auf dem Start- und Endbildschirm: Mittelpunkte der Figuren, nebeneinander zentriert. */
const PICK_Y = 128;
const PICK_GAP = 130;
const pickX = (i: number) => W / 2 + (i - (HEROES.length - 1) / 2) * PICK_GAP;

/** Nächste Figur in der Auswahl (dir = 1 rechts, -1 links), läuft im Kreis. */
export function nextHero(h: Hero, dir = 1): Hero {
  const i = HEROES.findIndex((x) => x.id === h);
  return HEROES[(i + dir + HEROES.length) % HEROES.length].id;
}

/** Welche Figur liegt bei (x, y)? */
export function heroAt(x: number, y: number): Hero | null {
  if (y < PICK_Y - 12 || y > PICK_Y + 80) return null;
  const i = HEROES.findIndex((_, i) => Math.abs(x - pickX(i)) < 50);
  return i < 0 ? null : HEROES[i].id;
}
/** Schalter unter der Überschrift: Tagestour, Mütze, Klang und Erfolge. */
export type ChipId = "tour" | "cap" | "sound" | "awards";
const CHIP_Y = 78, CHIP_H = 22;
/** Was neben dem Spielstand angezeigt wird. */
export interface View { meta: Meta; tour: boolean; showAwards: boolean; toast: { text: string; t: number } | null; calm: boolean }
function chips(ctx: CanvasRenderingContext2D, v: View): { id: ChipId; key: string; label: string; on: boolean; x: number; w: number }[] {
  const list: { id: ChipId; key: string; label: string; on: boolean }[] = [
    { id: "tour", key: "T", label: v.tour ? "Tagestour" : "Freie Runde", on: v.tour },
    { id: "cap", key: "M", label: capOf(v.meta.cap).name, on: v.meta.cap !== "post" },
    { id: "sound", key: "K", label: v.meta.sound ? "Klang an" : "Klang aus", on: v.meta.sound },
    { id: "awards", key: "E", label: `Erfolge ${v.meta.awards.length}/${AWARDS.length}`, on: v.showAwards },
  ];
  ctx.font = "600 12px system-ui, sans-serif";
  const sized = list.map((c) => ({ ...c, w: 38 + ctx.measureText(c.label).width }));
  let x = (W - sized.reduce((n, c) => n + c.w + 8, -8)) / 2;
  return sized.map((c) => { const at = x; x += c.w + 8; return { ...c, x: at }; });
}
const choosing = (s: State) => s.phase === "start" || s.phase === "over";

export function createGame(canvas: HTMLCanvasElement, pal: Palette): Game {
  const ctx = canvas.getContext("2d")!;
  // Zeichenfläche in der tatsächlichen Anzeigegröße (mal Pixeldichte), damit das
  // vergrößerte Spiel scharf bleibt; gezeichnet wird weiter in Spielkoordinaten W × H.
  const fit = () => {
    const scale = ((canvas.clientWidth || W) / W) * (window.devicePixelRatio || 1);
    const w = Math.round(W * scale), h = Math.round(H * scale);
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
  };
  fit();
  const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(fit);
  ro?.observe(canvas);
  const meta = loadMeta();
  const sound = createSound();
  const still = typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : null;
  const view: View = { meta, tour: false, showAwards: false, toast: null, calm: false };
  let god = false;
  const fresh = () => {
    const day = dayKey();
    const n = view.tour ? newTour(day, meta.tour.day === day ? meta.tour.best : 0, meta.hero) : newState(meta.best, meta.hero);
    n.god = god;
    n.cap = meta.cap;
    return n;
  };
  let s = fresh();
  const setHero = (h: Hero) => { s.hero = h; meta.hero = h; saveMeta(meta); };
  /** Neue Erfolge sofort sichern und kurz einblenden. */
  const reward = () => {
    const got = awardsFor(s, meta.awards);
    if (!got.length) return;
    meta.awards.push(...got);
    const a = AWARDS.find((x) => x.id === got[got.length - 1])!;
    view.toast = { text: `Erfolg: ${a.name} · neu: ${capOf(a.cap).name}`, t: 0 };
    saveMeta(meta);
  };
  let last = performance.now();
  let raf = 0;

  const frame = (now: number) => {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    const before = snapshot(s);
    step(s, dt);
    if (before.phase === "run") {
      reward();
      if (s.phase === "over") { recordRound(meta, s); saveMeta(meta); }
      const tone = meta.sound ? toneFor(before, snapshot(s)) : null;
      if (tone) sound.play(tone);
    }
    if (view.toast && (view.toast.t += dt) > TOAST_SECS) view.toast = null;
    view.calm = !!still?.matches;
    draw(ctx, s, pal, view);
    raf = requestAnimationFrame(frame);
  };
  raf = requestAnimationFrame(frame);

  const act = (id: ChipId) => {
    if (!choosing(s)) return;
    if (id === "tour") {
      view.tour = !view.tour;
      // Zurück zum Startbildschirm, damit Rekord und Überschrift zur gewählten Runde passen.
      s = fresh();
    } else if (id === "cap") s.cap = meta.cap = nextCap(meta.cap, meta.awards);
    else if (id === "sound") { meta.sound = !meta.sound; if (meta.sound) sound.play("point"); }
    else view.showAwards = !view.showAwards;
    saveMeta(meta);
  };

  return {
    press() {
      if (view.showAwards) { view.showAwards = false; return; }
      if (s.phase === "over") {
        // Wer beim letzten Treffer gerade springt, soll das Ergebnis noch sehen.
        if ((s.overFor ?? 0) < RESTART_LOCK) return;
        s = fresh();
      }
      s.phase = "run";
      const grounded = !s.jumping || !s.doubled;
      jump(s);
      if (meta.sound && grounded && s.jumping) sound.play("jump");
    },
    release() { release(s); },
    dive() { dive(s); },
    pause() { if (s.phase === "run") s.phase = "pause"; },
    busy: () => s.phase === "run" || s.phase === "pause",
    togglePause() {
      if (s.phase === "run") s.phase = "pause";
      else if (s.phase === "pause") s.phase = "run";
    },
    destroy() {
      cancelAnimationFrame(raf);
      ro?.disconnect();
      sound.destroy();
      // Mitten in der Runde geschlossen: Der Stand zählt trotzdem.
      if (s.phase === "run" || s.phase === "pause") { finish(s); recordRound(meta, s); saveMeta(meta); }
    },
    act,
    switchHero(dir = 1) { if (choosing(s) && !view.showAwards) setHero(nextHero(s.hero, dir)); },
    toggleGod() { god = !god; s.god = god; return god; },
    pick(x, y) {
      if (!choosing(s)) return false;
      if (view.showAwards) { view.showAwards = false; return true; }
      const chip = y >= CHIP_Y && y <= CHIP_Y + CHIP_H ? chips(ctx, view).find((c) => x >= c.x && x <= c.x + c.w) : undefined;
      if (chip) { act(chip.id); return true; }
      const h = heroAt(x, y);
      if (h) setHero(h);
      return !!h;
    },
  };
}

/** So lange steht ein neuer Erfolg unten im Bild. */
const TOAST_SECS = 3.5;

export function draw(ctx: CanvasRenderingContext2D, s: State, pal: Palette, view?: View) {
  const dark = isDark(pal.pane);
  // „Weniger Bewegung“ im System: kein Kippen, Wackeln, Drehen, Wetterleuchten und Blinken.
  const still = view?.calm ?? false;
  // Vergiftet: Die Welt schwankt und wabert (Anzeige oben bleibt ruhig). Klingt zum Ende hin ab.
  const trip = poisonStrength(s);
  ctx.save();
  if (trip > 0 && !still) {
    ctx.translate(W / 2, H / 2);
    ctx.rotate(Math.sin(s.t * 2.3) * 0.035 * trip);
    // Leicht vergrößert, damit beim Kippen keine leeren Ränder sichtbar werden.
    const zoom = 1 + 0.08 * trip;
    ctx.scale(zoom + Math.sin(s.t * 3.1) * 0.025 * trip, zoom + Math.cos(s.t * 2.7) * 0.03 * trip);
    ctx.translate(-W / 2 + Math.sin(s.t * 1.7) * 10 * trip, -H / 2 + Math.cos(s.t * 2.1) * 5 * trip);
  }
  // Erdbeben: Die ganze Welt wackelt kurz.
  if (s.shake && !still) {
    const k = Math.min(1, s.shake / QUAKE_SHAKE) * 5;
    ctx.translate(Math.sin(s.t * 71) * k, Math.cos(s.t * 53) * k * 0.6);
  }
  // Tornado: Das Bild dreht und verzieht sich, klingt langsam ab.
  const swirl = s.swirl && !still ? s.swirl / TORNADO_SWIRL : 0;
  if (swirl > 0) {
    ctx.translate(W / 2, H / 2);
    ctx.rotate(Math.sin(s.t * 7) * 0.08 * swirl);
    // So weit vergrößert, dass beim Drehen keine leeren Ecken sichtbar werden.
    const zoom = 1 + 0.24 * swirl;
    ctx.scale(zoom + Math.sin(s.t * 9) * 0.04 * swirl, zoom + Math.cos(s.t * 8) * 0.05 * swirl);
    ctx.translate(-W / 2, -H / 2);
  }
  // Himmel: ab dem Vulkan rauchig-rot, mit den Kometen nachtschwarz mit Sternen,
  // im Sturm (Stufe 12 bis 16) grau mit Regen, im Sandsturm staubig gelb.
  const volcano = s.level >= UNLOCK.lava;
  const weather = skyWeather(s.level);
  const space = s.level >= UNLOCK.comet && !weather;
  const sky = ctx.createLinearGradient(0, 0, 0, GROUND);
  const winter = weather === "snow";
  // Ab dem Winter (Stufe 15) hat sich der Vulkan beruhigt, und die Häuser brennen nicht mehr.
  const calm = s.level >= UNLOCK.hail;
  sky.addColorStop(0, winter ? "#26303f" : weather === "storm" ? "#151b26" : weather === "sand" ? "#5e4122" : space ? "#0b0d1c" : volcano ? (dark ? "#2a1418" : "#5a2a26") : dark ? "#1d2533" : "#dcecff");
  sky.addColorStop(1, winter ? "#8796ab" : weather === "storm" ? "#3d4a5c" : weather === "sand" ? "#b9874e" : space ? "#3a1c1c" : volcano ? (dark ? "#5a2a18" : "#e08a4a") : dark ? "#2b3446" : "#f6fbff");
  ctx.fillStyle = sky;
  ctx.fillRect(-20, -20, W + 40, H + 40);
  if (space) drawStars(ctx, s);
  // Wetterleuchten ab dem Gewitter.
  if (!still && weather === "storm" && s.level >= UNLOCK.thunder && Math.sin(s.t * 1.3) > 0.97) {
    ctx.fillStyle = "rgba(220,230,255,0.25)";
    ctx.fillRect(0, 0, W, GROUND);
  }
  if (s.level >= UNLOCK.volcano) {
    // Im Winter ist der Vulkan ruhig und hat eine Schneekappe.
    drawVolcano(ctx, s, volcano && !calm);
    if (winter) drawSnowCap(ctx);
  }

  // Häuser im Hintergrund (Parallaxe)
  const off = (s.dist * 0.35) % 180;
  for (let i = -1; i < 6; i++) {
    const x = i * 180 - off;
    const h = 70 + ((i + Math.floor(s.dist * 0.35 / 180)) % 3 + 3) % 3 * 22;
    ctx.fillStyle = volcano ? (dark ? "#3a2c30" : "#6e5354") : dark ? "#36405a" : "#c9d8ec";
    ctx.fillRect(x + 20, GROUND - h, 90, h);
    ctx.beginPath();
    ctx.moveTo(x + 12, GROUND - h);
    ctx.lineTo(x + 65, GROUND - h - 34);
    ctx.lineTo(x + 118, GROUND - h);
    ctx.fill();
    ctx.fillStyle = volcano ? "#ffb347" : dark ? "#e8c76a" : "#ffffff";
    ctx.fillRect(x + 38, GROUND - h + 16, 14, 14);
    ctx.fillRect(x + 78, GROUND - h + 16, 14, 14);
    if (winter) {
      // Schneeschicht auf dem Dach und auf den Fensterbänken.
      ctx.strokeStyle = "#f4f8fc"; ctx.lineWidth = 6; ctx.lineJoin = "round";
      ctx.beginPath(); ctx.moveTo(x + 10, GROUND - h + 1); ctx.lineTo(x + 65, GROUND - h - 34); ctx.lineTo(x + 120, GROUND - h + 1); ctx.stroke();
      ctx.fillStyle = "#f4f8fc";
      ctx.fillRect(x + 36, GROUND - h + 30, 18, 3); ctx.fillRect(x + 76, GROUND - h + 30, 18, 3);
    } else if (volcano && !calm && (i + Math.floor(s.dist * 0.35 / 180)) % 2 === 0) {
      // Die Stadt brennt: Flammen auf jedem zweiten Dach.
      drawFlames(ctx, x + 65, GROUND - h - 30, 26, s.t + i);
    }
  }

  // Boden mit Gehweg-Fugen
  ctx.fillStyle = winter ? "#e3e9f0" : dark ? "#3a3a3a" : "#d6d6d6";
  ctx.fillRect(0, GROUND, W, H - GROUND);
  ctx.fillStyle = winter ? "#c4cfdb" : dark ? "#4a4a4a" : "#bdbdbd";
  ctx.fillRect(0, GROUND, W, 3);
  const tiles = s.dist % 48;
  for (let x = -tiles; x < W; x += 48) ctx.fillRect(x, GROUND + 3, 2, H - GROUND);

  for (const th of s.things) {
    // Umgeworfene Gegner kippen nach hinten um und bleiben liegen.
    const fallen = th.knocked !== undefined;
    if (fallen) {
      const a = Math.min(1, th.knocked! * 5) * (Math.PI / 2);
      ctx.save();
      ctx.translate(th.x + th.w, th.y + th.h);
      ctx.rotate(a);
      ctx.translate(-(th.x + th.w), -(th.y + th.h));
    }
    if (th.kind === "box") drawBox(ctx, th, pal);
    else if (th.kind === "parcel") drawParcel(ctx, th, pal, s.carrying > 0);
    else if (th.kind === "pickup") { if (!th.done) drawPackage(ctx, th.x, th.y, th.w, th.h); }
    else if (th.kind === "dog") drawDog(ctx, th, s.t, dark);
    else if (th.kind === "senior") drawSenior(ctx, th, s.t, dark);
    else if (th.kind === "chaser") drawRunner(ctx, th, s.t, "#5b6b7f", false, dark);
    else if (th.kind === "thief") drawRunner(ctx, th, s.t, "#2b2b3a", true, dark);
    else if (th.kind === "drone") drawDrone(ctx, th, s.t, dark);
    else if (th.kind === "monitor") drawMonitor(ctx, th);
    else if (th.kind === "bluescreen") drawBluescreen(ctx, th);
    else if (th.zapped !== undefined) drawZapped(ctx, th);
    else if (th.kind === "tux") { if (!th.done) drawPenguin(ctx, th, s.t); }
    else if (th.kind === "stormtux") { if (!th.done) drawPenguin(ctx, th, s.t, true); }
    else if (th.kind === "rollator") drawRollator(ctx, th.x, th.y + 2, dark, th.vy !== undefined && th.y < GROUND - th.h ? s.t * 9 : 0);
    else if (th.kind === "pigeon") drawPigeon(ctx, th, s.t);
    else if (th.kind === "poison") { if (!th.done) drawPoison(ctx, th); }
    else if (th.kind === "heart") { if (!th.done) drawHeart(ctx, th); }
    else if (th.kind === "lava") drawLava(ctx, th, s.t);
    else if (th.kind === "comet") drawComet(ctx, th, s);
    else if (th.kind === "robot") drawRobot(ctx, th.x, th.y, s.t, robotGlow(th));
    else if (th.kind === "laser") drawLaser(ctx, th, s);
    else if (th.kind === "car") drawCar(ctx, th, dark);
    else if (th.kind === "manhole") drawManhole(ctx, th, dark);
    else if (th.kind === "lizard") { if (!th.done) drawLizard(ctx, th, s.t); }
    else if (th.kind === "quake") drawQuake(ctx, th);
    else if (th.kind === "debris") drawDebris(ctx, th, s.t);
    else if (th.kind === "gift") { if (!th.done) drawGift(ctx, th.x, th.y, th.w, th.h, th.coat ?? 0); }
    else if (th.kind === "santa") drawSanta(ctx, th, s.t, (s.gifts ?? 0) > 0);
    else if (th.kind === "iceblock") drawIceBlock(ctx, th);
    else if (th.kind === "cloud") drawCloud(ctx, th, s.t);
    else if (th.kind === "scorch") drawScorch(ctx, th, s.t);
    else if (th.kind === "hail") drawHail(ctx, th);
    else if (th.kind === "boulder") drawBoulder(ctx, th);
    else if (th.kind === "ufo") drawUfo(ctx, th, s.t, robotGlow(th, UFO_CHARGE));
    else if (th.kind === "tornado") drawTornado(ctx, th, s.t);
    else if (th.kind === "blackhole") drawBlackhole(ctx, th, s.t);
    else if (th.kind === "office") drawOffice(ctx, th, dark);
    else if (th.kind === "dust") { /* Staubwand kommt erst nach allen Dingen. */ }
    else drawFence(ctx, th, dark);
    if (fallen) ctx.restore();
  }
  // Regen im Sturm, Staubwand im Sandsturm: liegen über allem außer der Spielfigur.
  if (weather === "storm") drawRain(ctx, s);
  if (winter) drawSnow(ctx, s);
  for (const th of s.things) if (th.kind === "dust") drawDust(ctx, th, s.t);
  // Warnpfeil, solange ein Verfolger noch links außerhalb ist.
  if (s.things.some((th) => th.kind === "chaser" && !th.done && th.x < 0) && Math.floor(s.t * 6) % 2) {
    ctx.fillStyle = "#d13438";
    ctx.beginPath();
    ctx.moveTo(6, GROUND - 22); ctx.lineTo(20, GROUND - 32); ctx.lineTo(20, GROUND - 12); ctx.closePath();
    ctx.fill();
  }

  if (still && s.hurt > 0) ctx.globalAlpha = 0.55;
  if (still || !(s.hurt > 0 && Math.floor(s.hurt * 12) % 2)) {
    if (s.fell !== undefined) {
      // Halb im Gully versunken.
      ctx.save();
      ctx.beginPath(); ctx.rect(0, 0, W, GROUND + 3); ctx.clip();
      ctx.translate(0, 26);
      drawPostman(ctx, s, pal);
      ctx.restore();
    } else drawPostman(ctx, s, pal);
    if (s.zap) drawZapAura(ctx, s);
    if (s.frozen) drawFrozen(ctx, s);
    // Hoch aus dem Bild gewirbelt: Pfeil am oberen Rand zeigt, wo der Postbote ist.
    if (s.y + PH < 0) {
      ctx.fillStyle = "#ffcc00";
      ctx.beginPath(); ctx.moveTo(PX + 12, 4); ctx.lineTo(PX + 4, 16); ctx.lineTo(PX + 20, 16); ctx.closePath(); ctx.fill();
    }
    // Getragene Pakete als Stapel vor dem Bauch.
    for (let i = 0; i < s.carrying; i++) drawPackage(ctx, PX + PW - 4, s.y + 16 - i * 9, 14, 10);
    // Geschenke obendrauf.
    for (let i = 0; i < (s.gifts ?? 0); i++) drawGift(ctx, PX + PW - 3, s.y + 16 - (s.carrying + i) * 10, 12, 10, i);
  }
  ctx.globalAlpha = 1;
  for (const b of s.bolts ?? []) drawZapBolt(ctx, PX + PW / 2, s.y + 18, b.x, b.y, 1 - b.t / 0.25, s.t);
  // Ausrufezeichen über dem Postboten, kurz bevor ein Verfolger von hinten auftaucht.
  // Wütender Senior: Ausrufezeichen kurz bevor er den Rollator wirft.
  if (s.phase === "run") {
    for (const th of s.things) if (seniorWarning(th)) drawAlert(ctx, th.x + th.w / 2, th.y - 18, s.t);
  }
  if (s.phase === "run" && chaserComing(s)) {
    const bob = Math.sin(s.t * 14) * 2;
    ctx.fillStyle = "#d13438";
    ctx.beginPath(); ctx.arc(PX + 12, s.y - 22 + bob, 9, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = "#ffffff";
    ctx.font = "bold 13px system-ui, sans-serif";
    ctx.textAlign = "center";
    ctx.fillText("!", PX + 12, s.y - 17 + bob);
  }
  ctx.restore();
  if (trip > 0) drawTrip(ctx, s, still ? trip * 0.3 : trip);
  if (swirl > 0) drawSwirl(ctx, s, swirl);

  ctx.font = "bold 14px system-ui, sans-serif";
  ctx.textAlign = "center";
  for (const p of s.pops) {
    ctx.globalAlpha = 1 - p.t / 0.9;
    if (p.text === LIZARD_HERE) {
      ctx.save();
      ctx.font = `500 22px Georgia, "Times New Roman", serif`;
      ctx.fillStyle = "#c8141c";
      ctx.fillText(p.text.toUpperCase(), p.x + 12, p.y - p.t * 30);
      ctx.restore();
      continue;
    }
    // Umrandet, damit der Text auch vor Häusern, Feuer und dunklem Himmel lesbar bleibt.
    const night = dark || volcano, good = p.text.startsWith("+");
    ctx.lineWidth = 3.5;
    ctx.lineJoin = "round";
    ctx.strokeStyle = night ? "rgba(12,14,22,0.9)" : "rgba(255,255,255,0.95)";
    ctx.strokeText(p.text, p.x + 12, p.y - p.t * 30);
    ctx.fillStyle = good ? (night ? "#ffd84a" : pal.accent) : night ? "#ff9aa2" : "#c42b1c";
    ctx.fillText(p.text, p.x + 12, p.y - p.t * 30);
  }
  ctx.globalAlpha = 1;
  if (s.shout) drawShout(ctx, s.shout.text, s.shout.t);
  if (s.rest) drawArrival(ctx, s, still);

  // Anzeige
  ctx.textAlign = "left";
  ctx.fillStyle = dark || volcano ? "#f0f0f0" : "#242424";
  ctx.font = "600 15px system-ui, sans-serif";
  const mail = `✉ ${s.delivered} zugestellt`;
  ctx.fillText(mail, 14, 24);
  let counterX = 14 + ctx.measureText(mail).width + 22;
  ctx.textAlign = "right";
  ctx.fillStyle = dark || volcano ? "#ff6b75" : "#d13438";
  ctx.fillText("♥".repeat(Math.max(0, s.hearts)) + "♡".repeat(HEARTS - Math.max(0, s.hearts)), W - 14, 24);
  ctx.fillStyle = dark || volcano ? "#f0f0f0" : "#242424";
  ctx.font = "12px system-ui, sans-serif";
  ctx.fillText(`${s.tour ? "Tagesrekord" : "Rekord"} ${s.best}`, W - 14, 42);
  ctx.textAlign = "left";
  ctx.fillText(`Stufe ${s.level}`, 14, 42);
  // Zeile darunter (Stufe, Serie) endet hier; die Meterangaben unter den Zählern dürfen sie nicht überdecken.
  ctx.font = "bold 12px system-ui, sans-serif";
  const serieEnd = 74 + (bonusActive(s) ? ctx.measureText(`Bonus ×2 · Serie ${s.streak}`).width : s.streak > 0 ? ctx.measureText(`Serie ${s.streak}/${bonusAfter(s)}`).width : -60);
  counterX = Math.max(counterX, serieEnd + 16);
  // Zähler für Pakete und Geschenke, darunter die Entfernung zum nächsten Paketkasten/Weihnachtsmann.
  const lightHud = dark || volcano;
  const drops = s.phase === "run" && bannerShown(s) ? [] : nextDrops(s);
  for (const [kind, icon, have, max] of [["parcel", "📦", s.carrying, PARCEL_MAX], ["santa", "🎁", s.gifts ?? 0, GIFT_MAX]] as const) {
    const drop = drops.find((d) => d.kind === kind);
    if (!have && !drop) continue;
    ctx.font = "600 15px system-ui, sans-serif";
    ctx.fillStyle = lightHud ? "#f0f0f0" : "#242424";
    const label = `${icon} ${have}/${max}`;
    ctx.fillText(label, counterX, 24);
    if (drop) {
      ctx.font = "bold 12px system-ui, sans-serif";
      ctx.fillStyle = have ? (lightHud ? "#ffd84a" : pal.accent) : lightHud ? "#c8c8c8" : "#616161";
      ctx.fillText(`${drop.m} m`, counterX + 21, 42);
    }
    ctx.font = "600 15px system-ui, sans-serif";
    counterX += ctx.measureText(label).width + 22;
  }
  ctx.fillStyle = lightHud ? "#f0f0f0" : "#242424";
  ctx.font = "12px system-ui, sans-serif";
  // Mitte oben: Zustände und Godmode untereinander.
  const notes: [string, string][] = [];
  if (s.poison > 0) notes.push([`Vergiftet: kein Doppelsprung (${Math.ceil(s.poison)} s)`, "#3fae49"]);
  if (s.shield > 0) notes.push([`Postrüstung: ${Math.ceil(s.shield)} s`, dark || volcano ? "#ffd84a" : "#7a5c00"]);
  if (s.zap) notes.push([`Blitzkraft: ${Math.ceil(s.zap)} s`, "#4fb4ff"]);
  if (s.frozen) notes.push([`Eingefroren: kein Sprung (${Math.ceil(s.frozen)} s)`, "#9fdcff"]);
  if (s.god) notes.push(["Godmode", dark || volcano ? "rgba(240,240,240,0.6)" : "rgba(36,36,36,0.6)"]);
  ctx.textAlign = "center";
  ctx.font = "bold 13px system-ui, sans-serif";
  notes.forEach(([text, color], i) => { ctx.fillStyle = color; ctx.fillText(text, W / 2, 22 + i * 17); });
  ctx.textAlign = "left";
  ctx.fillStyle = dark || volcano ? "#f0f0f0" : "#242424";
  ctx.font = "12px system-ui, sans-serif";
  // Serie bis zum Bonus, danach „Bonus ×2“.
  if (bonusActive(s)) {
    ctx.fillStyle = pal.accent;
    ctx.font = "bold 12px system-ui, sans-serif";
    ctx.fillText(`Bonus ×2 · Serie ${s.streak}`, 74, 42);
  } else if (s.streak > 0) {
    ctx.fillText(`Serie ${s.streak}/${bonusAfter(s)}`, 74, 42);
  }

  // Aufstieg: einblenden, was neu dazukommt (Symbol und kurzes Wort).
  if (s.phase === "run" && bannerShown(s)) drawBanner(ctx, s, pal, dark || volcano);

  if (s.phase !== "run") {
    ctx.fillStyle = dark ? "rgba(0,0,0,0.55)" : "rgba(255,255,255,0.75)";
    ctx.fillRect(0, 0, W, H);
    ctx.fillStyle = dark ? "#ffffff" : "#242424";
    ctx.textAlign = "center";
    const pick = choosing(s);
    if (s.phase === "pause") {
      ctx.font = "bold 24px system-ui, sans-serif";
      ctx.fillText("Pause", W / 2, 58);
      drawKeyHelp(ctx, pal, dark, 82);
      ctx.font = "600 15px system-ui, sans-serif";
      ctx.fillStyle = pal.accent;
      ctx.textAlign = "center";
      ctx.fillText("Leertaste oder P: weiter", W / 2, 262);
    } else {
      ctx.font = "bold 22px system-ui, sans-serif";
      const title = s.phase === "start" ? (s.tour ? `Tagestour vom ${s.tour.split("-").reverse().join(".")}` : heroTitle(s.hero))
        : `Feierabend! ${s.delivered} ${s.delivered === 1 ? "Punkt" : "Punkte"} auf Stufe ${s.level}`;
      ctx.fillText(title, W / 2, 40);
      ctx.font = "14px system-ui, sans-serif";
      const sub = s.phase === "start"
        ? (s.tour ? `Heute bekommen alle dieselbe Strecke. Dein Tagesrekord: ${s.best}` : `Spring an die Briefkästen. Deine Stärke: ${HEROES.find((h) => h.id === s.hero)!.perk}.`)
        : s.cheated ? "Mit Godmode gespielt, zählt nicht für Rekorde." : s.record ? (s.tour ? "Neuer Tagesrekord!" : "Neuer Rekord!") : `${s.tour ? "Tagesrekord" : "Rekord"}: ${s.best}`;
      ctx.fillText(sub, W / 2, 64);
      if (pick) drawHeroPicker(ctx, s, pal, dark);
      if (view) drawChips(ctx, view, pal, dark);
      if (s.phase === "over") drawResult(ctx, s, dark);
      if (view?.meta.top.length) drawTop(ctx, view.meta, dark);
      ctx.textAlign = "center";
      ctx.font = "600 15px system-ui, sans-serif";
      ctx.fillStyle = pal.accent;
      ctx.fillText(s.phase === "over" ? "Leertaste: neue Runde" : "Leertaste: los geht's", W / 2, 230);
      drawKeyRow(ctx, dark, 248, [
        [["Leertaste"], "springen, in der Luft: Doppelsprung"],
        [["↓"], "schnell fallen"],
        [["←", "→"], "Figur"],
        [["P"], "Pause"],
        [["Esc"], "Schließen"],
      ]);
    }
  }
  if (view?.showAwards && choosing(s)) drawAwards(ctx, view.meta, pal, dark);
  if (view?.toast) drawToast(ctx, view.toast);
}

/** Wie die Dinge heißen, an denen eine Runde scheitern kann. */
const CAUSES: Partial<Record<Kind, string>> = {
  dog: "Hund", fence: "Zaun", senior: "Senior", rollator: "Rollator", car: "Auto", manhole: "Gully", chaser: "Verfolger", thief: "Dieb",
  monitor: "Elektroschrott", bluescreen: "Bluescreen", lava: "Lava", comet: "Komet", robot: "Kampfroboter", laser: "Laser",
  quake: "Erdspalte", debris: "Sturmtrümmer", cloud: "Blitz", scorch: "Strompfütze", hail: "Hagel", ufo: "Ufo", boulder: "Felsbrocken", blackhole: "Schwarzes Loch",
};
export const causeName = (k: Kind) => CAUSES[k] ?? "Pech";

function drawChips(ctx: CanvasRenderingContext2D, v: View, pal: Palette, dark: boolean) {
  for (const c of chips(ctx, v)) {
    ctx.fillStyle = dark ? "rgba(255,255,255,0.1)" : "rgba(255,255,255,0.95)";
    ctx.strokeStyle = c.on ? pal.accent : dark ? "rgba(255,255,255,0.25)" : "rgba(0,0,0,0.18)";
    ctx.lineWidth = c.on ? 2 : 1;
    ctx.beginPath(); ctx.roundRect(c.x, CHIP_Y, c.w, CHIP_H, 11); ctx.fill(); ctx.stroke();
    ctx.textAlign = "left";
    ctx.font = "600 12px system-ui, sans-serif";
    ctx.fillStyle = dark ? "#a8a8a8" : "#6a6a6a";
    ctx.fillText(c.key, c.x + 10, CHIP_Y + 15);
    ctx.fillStyle = dark ? "#f0f0f0" : "#242424";
    ctx.fillText(c.label, c.x + 26, CHIP_Y + 15);
  }
}

/** Kleine Tabelle auf dem Endbildschirm: Überschrift, darunter Zeilen mit Wert rechts. */
function drawTable(ctx: CanvasRenderingContext2D, x: number, w: number, title: string, rows: [string, string][], dark: boolean) {
  ctx.textAlign = "left";
  ctx.font = "600 13px system-ui, sans-serif";
  ctx.fillStyle = dark ? "#ffffff" : "#242424";
  ctx.fillText(title, x, 118);
  ctx.font = "12px system-ui, sans-serif";
  rows.forEach(([a, b], i) => {
    const y = 137 + i * 16;
    ctx.textAlign = "left"; ctx.fillStyle = dark ? "#c8c8c8" : "#4a4a4a"; ctx.fillText(a, x, y);
    ctx.textAlign = "right"; ctx.fillStyle = dark ? "#ffffff" : "#242424"; ctx.fillText(b, x + w, y);
  });
}

function drawResult(ctx: CanvasRenderingContext2D, s: State, dark: boolean) {
  const st = s.stats;
  drawTable(ctx, 16, 150, "Diese Runde", [
    ["Briefe", String(st.boxes)], ["Pakete, Geschenke", String(st.parcels + st.gifts)], ["Längste Serie", String(st.bestStreak)],
    ["Umgehauen", String(st.knocked)], ["Ende durch", st.cause ? causeName(st.cause) : "Feierabend"],
  ], dark);
}

function drawTop(ctx: CanvasRenderingContext2D, m: Meta, dark: boolean) {
  drawTable(ctx, W - 166, 150, "Beste freie Runden", m.top.map((r, i) => [`${i + 1}.  ${r.day.slice(8)}.${r.day.slice(5, 7)}. · Stufe ${r.level}`, String(r.points)]), dark);
}

/** Liste aller Erfolge mit ihren Mützen. */
function drawAwards(ctx: CanvasRenderingContext2D, m: Meta, pal: Palette, dark: boolean) {
  ctx.fillStyle = dark ? "#1b1f27" : "#ffffff";
  ctx.fillRect(0, 0, W, H);
  ctx.textAlign = "center";
  ctx.font = "bold 20px system-ui, sans-serif";
  ctx.fillStyle = dark ? "#ffffff" : "#242424";
  ctx.fillText(`Erfolge ${m.awards.length}/${AWARDS.length}`, W / 2, 32);
  AWARDS.forEach((a, i) => {
    const have = m.awards.includes(a.id), x = 24 + (i % 3) * 242, y = 52 + Math.floor(i / 3) * 64;
    ctx.fillStyle = have ? (dark ? "#22382a" : "#e6f5e7") : dark ? "#262b35" : "#f2f3f5";
    ctx.beginPath(); ctx.roundRect(x, y, 228, 56, 10); ctx.fill();
    ctx.save();
    if (!have) ctx.globalAlpha = 0.35;
    drawCap(ctx, a.cap, x + 6, y + 28);
    ctx.restore();
    ctx.textAlign = "left";
    ctx.fillStyle = dark ? "#ffffff" : "#242424";
    ctx.font = "600 13px system-ui, sans-serif";
    ctx.fillText(a.name, x + 42, y + 18);
    ctx.font = "11px system-ui, sans-serif";
    ctx.fillStyle = dark ? "#c8c8c8" : "#4a4a4a";
    ctx.fillText(a.hint, x + 42, y + 33, 180);
    ctx.fillText(have ? `${capOf(a.cap).name} ✓` : `schaltet ${capOf(a.cap).name} frei`, x + 42, y + 47, 180);
  });
  ctx.textAlign = "center";
  ctx.font = "600 14px system-ui, sans-serif";
  ctx.fillStyle = pal.accent;
  ctx.fillText("E oder Leertaste: zurück", W / 2, 266);
}

function drawToast(ctx: CanvasRenderingContext2D, toast: { text: string; t: number }) {
  ctx.save();
  ctx.globalAlpha = Math.min(1, toast.t * 5, (TOAST_SECS - toast.t) * 2);
  ctx.font = "600 13px system-ui, sans-serif";
  const w = ctx.measureText(toast.text).width + 28;
  ctx.fillStyle = "rgba(20,24,32,0.92)";
  ctx.beginPath(); ctx.roundRect((W - w) / 2, H - 34, w, 26, 13); ctx.fill();
  ctx.fillStyle = "#ffd84a";
  ctx.textAlign = "center";
  ctx.fillText(toast.text, W / 2, H - 16.5);
  ctx.restore();
}

/** Postamt nach Stufe 20: gelbes Haus mit Posthorn, Uhr und offener Tür. */
function drawOffice(ctx: CanvasRenderingContext2D, th: Thing, dark: boolean) {
  const { x, y, w } = th, mid = x + w / 2;
  ctx.fillStyle = dark ? "#d9ab00" : "#ffcc00";
  ctx.fillRect(x, y + 24, w, th.h - 24);
  ctx.fillStyle = "#5b3a1e";
  ctx.beginPath(); ctx.moveTo(x - 10, y + 24); ctx.lineTo(mid, y - 16); ctx.lineTo(x + w + 10, y + 24); ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#ffffff";
  ctx.beginPath(); ctx.arc(mid, y + 9, 9, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "#2b2b3a"; ctx.lineWidth = 1.5;
  // Fünf Uhr: Feierabend.
  ctx.beginPath(); ctx.moveTo(mid, y + 2); ctx.lineTo(mid, y + 9); ctx.lineTo(mid + 2.5, y + 13.5); ctx.stroke();
  ctx.fillStyle = "#2b2b3a";
  ctx.font = "bold 15px system-ui, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText("POSTAMT", mid, y + 44);
  for (const wx of [x + 16, x + w - 44]) {
    ctx.fillStyle = "#fff3c4"; ctx.fillRect(wx, y + 58, 28, 26);
    ctx.strokeStyle = "#5b3a1e"; ctx.lineWidth = 2; ctx.strokeRect(wx, y + 58, 28, 26);
  }
  ctx.fillStyle = "#3a2412"; ctx.fillRect(mid - 19, y + 60, 38, 60);
  ctx.fillStyle = "#ffe9a6"; ctx.fillRect(mid - 15, y + 64, 30, 56);
}

/** Pause am Postamt: Konfetti und Bonus. */
function drawArrival(ctx: CanvasRenderingContext2D, s: State, still: boolean) {
  const t = OFFICE_SECS - s.rest!;
  const colors = ["#ffcc00", "#d13438", "#1f6feb", "#3fae49", "#ffffff"];
  ctx.save();
  ctx.globalAlpha = Math.min(1, t * 4, s.rest! * 3);
  for (let i = 0; i < 70; i++) {
    ctx.fillStyle = colors[i % colors.length];
    ctx.fillRect((i * 137) % W + (still ? 0 : Math.sin(t * 3 + i) * 8), ((i * 59) % H + (still ? 0 : t * (50 + (i % 4) * 20))) % GROUND, 5, 4);
  }
  ctx.fillStyle = "rgba(20,24,32,0.88)";
  ctx.beginPath(); ctx.roundRect(W / 2 - 80, 62, 340, 84, 12); ctx.fill();
  ctx.textAlign = "center";
  ctx.fillStyle = "#ffd84a";
  ctx.font = "bold 24px system-ui, sans-serif";
  ctx.fillText("Tour geschafft!", W / 2 + 90, 94);
  ctx.fillStyle = "#f0f0f0";
  ctx.font = "14px system-ui, sans-serif";
  ctx.fillText(`${s.hearts} × ♥ = +${s.officeBonus} Punkte`, W / 2 + 90, 116);
  ctx.fillText("Gleich geht es endlos weiter.", W / 2 + 90, 135);
  ctx.restore();
}

/** Eine Taste als kleine Kappe; gibt die Breite zurück. */
function drawKey(ctx: CanvasRenderingContext2D, x: number, y: number, label: string, dark: boolean): number {
  ctx.font = "600 12px system-ui, sans-serif";
  const w = Math.max(22, ctx.measureText(label).width + 14);
  ctx.fillStyle = dark ? "#1b1f27" : "#c9ced6";
  ctx.beginPath(); ctx.roundRect(x, y + 2, w, 20, 5); ctx.fill();
  ctx.fillStyle = dark ? "#3a4150" : "#ffffff";
  ctx.strokeStyle = dark ? "#59627a" : "#b9bfc9";
  ctx.lineWidth = 1;
  ctx.beginPath(); ctx.roundRect(x, y, w, 20, 5); ctx.fill(); ctx.stroke();
  ctx.fillStyle = dark ? "#f0f0f0" : "#242424";
  ctx.textAlign = "center";
  ctx.fillText(label, x + w / 2, y + 14);
  return w;
}

type KeyItem = [string[], string];

function keyItemWidth(ctx: CanvasRenderingContext2D, [keys, text]: KeyItem): number {
  ctx.font = "600 12px system-ui, sans-serif";
  const caps = keys.reduce((n, k) => n + Math.max(22, ctx.measureText(k).width + 14) + 4, 0);
  ctx.font = "12px system-ui, sans-serif";
  return caps + 3 + ctx.measureText(text).width;
}

function drawKeyItem(ctx: CanvasRenderingContext2D, dark: boolean, x: number, y: number, [keys, text]: KeyItem) {
  for (const k of keys) x += drawKey(ctx, x, y, k, dark) + 4;
  ctx.font = "12px system-ui, sans-serif";
  ctx.fillStyle = dark ? "#d0d0d0" : "#424242";
  ctx.textAlign = "left";
  ctx.fillText(text, x + 3, y + 14);
}

/** Tastenkürzel nebeneinander, mittig. */
function drawKeyRow(ctx: CanvasRenderingContext2D, dark: boolean, y: number, items: KeyItem[]) {
  const gap = 18;
  const widths = items.map((it) => keyItemWidth(ctx, it));
  let x = (W - widths.reduce((a, b) => a + b, 0) - gap * (items.length - 1)) / 2;
  items.forEach((it, i) => { drawKeyItem(ctx, dark, x, y, it); x += widths[i] + gap; });
}

/** Ausführliche Steuerung für den Pausenbildschirm: Tasten links, Erklärung rechts. */
function drawKeyHelp(ctx: CanvasRenderingContext2D, pal: Palette, dark: boolean, y: number) {
  const rows: KeyItem[] = [
    [["Leertaste"], "Springen (auch ↑ oder W, Klick ins Spiel)"],
    [["Leertaste"], "gedrückt halten: höher springen"],
    [["Leertaste"], "in der Luft nochmal: Doppelsprung"],
    [["↓"], "in der Luft: schnell fallen (auch S)"],
    [["P"], "Pause und weiter"],
    [["Esc"], "Spiel schließen"],
  ];
  const left = W / 2 - 170;
  ctx.fillStyle = dark ? "rgba(255,255,255,0.06)" : "rgba(255,255,255,0.85)";
  ctx.strokeStyle = dark ? "rgba(255,255,255,0.15)" : "rgba(0,0,0,0.1)";
  ctx.beginPath(); ctx.roundRect(left - 20, y - 12, 380, rows.length * 26 + 16, 12); ctx.fill(); ctx.stroke();
  rows.forEach((r, i) => drawKeyItem(ctx, dark, left, y + i * 26, r));
  void pal;
}

/** Beide Figuren nebeneinander, die gewählte hervorgehoben. */
function drawHeroPicker(ctx: CanvasRenderingContext2D, s: State, pal: Palette, dark: boolean) {
  HEROES.forEach((h, i) => {
    const cx = pickX(i), on = s.hero === h.id;
    ctx.fillStyle = on ? (dark ? "rgba(255,255,255,0.14)" : "rgba(255,255,255,0.95)") : "rgba(0,0,0,0)";
    ctx.strokeStyle = on ? pal.accent : dark ? "rgba(255,255,255,0.25)" : "rgba(0,0,0,0.15)";
    ctx.lineWidth = on ? 2.5 : 1;
    ctx.beginPath(); ctx.roundRect(cx - 56, PICK_Y - 12, 112, 92, 12); ctx.fill(); ctx.stroke();
    ctx.save();
    ctx.translate(cx, PICK_Y + 22);
    ctx.scale(1.3, 1.3);
    drawPostman(ctx, { ...s, phase: "start", poison: 0, shield: 0 }, pal, -10, -22, h.id);
    ctx.restore();
    ctx.font = on ? "bold 14px system-ui, sans-serif" : "14px system-ui, sans-serif";
    ctx.fillStyle = on ? pal.accent : dark ? "#e0e0e0" : "#424242";
    ctx.textAlign = "center";
    ctx.fillText(h.name, cx, PICK_Y + 71);
  });
}

function drawPostman(ctx: CanvasRenderingContext2D, s: State, pal: Palette, x = PX, y = s.y, hero: Hero = s.hero) {
  if (hero === "bot") {
    drawBot(ctx, s, x, y);
    // Der Briefbot trägt von Haus aus keine Mütze.
    if (s.cap && s.cap !== "post") drawCap(ctx, s.cap, x, y - 2);
    drawArmor(ctx, s, x, y);
    return;
  }
  const run = s.phase === "run" && !s.jumping ? Math.sin(s.t * 18) : 0;
  const her = hero === "kerstin";
  // Briefkerstin: Pferdeschwanz hinter dem Kopf, wippt beim Laufen.
  if (her) {
    const swing = s.phase === "run" ? Math.sin(s.t * 18) * 1.5 + (s.jumping ? -2 : 0) : 0;
    ctx.fillStyle = "#8a4b22";
    ctx.beginPath(); ctx.ellipse(x + 4, y + 9 + swing, 4, 6.5, 0.5, 0, Math.PI * 2); ctx.fill();
    ctx.beginPath(); ctx.arc(x + 9, y + 7, 5, 0, Math.PI * 2); ctx.fill();
  }
  // Beine
  ctx.strokeStyle = "#2b2b3a";
  ctx.lineWidth = 5;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(x + 9, y + 30); ctx.lineTo(x + 9 + run * 6, y + PH);
  ctx.moveTo(x + 15, y + 30); ctx.lineTo(x + 15 - run * 6, y + PH);
  ctx.stroke();
  const sick = s.poison > 0;
  // Körper in Akzentfarbe, vergiftet grün
  ctx.fillStyle = sick ? "#3fae49" : pal.accent;
  roundRect(ctx, x + 2, y + 13, 20, 19, 5);
  if (her) {
    // Rock über den Beinen
    ctx.beginPath();
    ctx.moveTo(x + 3, y + 26); ctx.lineTo(x + 21, y + 26); ctx.lineTo(x + 24, y + 34); ctx.lineTo(x, y + 34); ctx.closePath();
    ctx.fill();
  }
  // Tasche mit Brief
  ctx.fillStyle = "#8a5a2b";
  roundRect(ctx, x - 4, y + 18, 12, 12, 3);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(x - 2, y + 15, 8, 5);
  // Kopf und Mütze
  ctx.fillStyle = sick ? "#9bdc7a" : "#f2c9a0";
  ctx.beginPath(); ctx.arc(x + 13, y + 8, 7, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(x + 16, y + 7, 2, 2);
  if (her) {
    // Haarsträhne unter der Mütze
    ctx.fillStyle = "#8a4b22";
    ctx.fillRect(x + 6, y + 3, 5, 5);
    ctx.fillStyle = sick ? "#7cc760" : "#e89a8c";
    ctx.beginPath(); ctx.arc(x + 15, y + 11, 1.6, 0, Math.PI * 2); ctx.fill();
  }
  drawCap(ctx, s.cap ?? "post", x, y);
  drawArmor(ctx, s, x, y);
}

/** Briefbot: gelber Postroboter mit Antenne, Visier und Posthorn auf der Brust. */
function drawBot(ctx: CanvasRenderingContext2D, s: State, x: number, y: number) {
  const run = s.phase === "run" && !s.jumping ? Math.sin(s.t * 18) : 0;
  const sick = s.poison > 0;
  const shell = sick ? "#a6d64a" : "#ffcc00";
  const edge = sick ? "#5f8f22" : "#c79a00";
  // Beine aus Metall mit Füßen
  ctx.strokeStyle = "#7d8590";
  ctx.lineWidth = 4;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(x + 8, y + 30); ctx.lineTo(x + 8 + run * 6, y + PH - 2);
  ctx.moveTo(x + 16, y + 30); ctx.lineTo(x + 16 - run * 6, y + PH - 2);
  ctx.stroke();
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(x + 4 + run * 6, y + PH - 3, 8, 3);
  ctx.fillRect(x + 12 - run * 6, y + PH - 3, 8, 3);
  // Rumpf
  ctx.fillStyle = shell;
  roundRect(ctx, x + 1, y + 13, 22, 19, 4);
  ctx.strokeStyle = edge;
  ctx.lineWidth = 1.5;
  ctx.strokeRect(x + 1.75, y + 13.75, 20.5, 17.5);
  // Posthorn auf der Brust
  ctx.strokeStyle = "#2b2b3a";
  ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.arc(x + 13, y + 22, 3.5, 0, Math.PI * 2); ctx.stroke();
  ctx.beginPath(); ctx.moveTo(x + 9.5, y + 22); ctx.lineTo(x + 6, y + 20); ctx.lineTo(x + 6, y + 24); ctx.closePath(); ctx.stroke();
  // Tasche mit Brief, wie bei den Kollegen
  ctx.fillStyle = "#8a5a2b";
  roundRect(ctx, x - 4, y + 18, 12, 12, 3);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(x - 2, y + 15, 8, 5);
  // Hals und Kopf
  ctx.fillStyle = "#7d8590";
  ctx.fillRect(x + 10, y + 10, 5, 4);
  ctx.fillStyle = shell;
  roundRect(ctx, x + 4, y - 1, 18, 12, 3);
  ctx.strokeStyle = edge;
  ctx.lineWidth = 1.5;
  ctx.strokeRect(x + 4.75, y - 0.25, 16.5, 10.5);
  // Visier mit Leuchtauge, blinzelt ab und zu
  ctx.fillStyle = "#2b2b3a";
  roundRect(ctx, x + 10, y + 2, 11, 5, 2);
  const blink = Math.floor(s.t * 2) % 6 === 0 && s.t % 0.5 < 0.12;
  ctx.fillStyle = sick ? "#7cff6b" : "#4fd1ff";
  if (!blink) ctx.fillRect(x + 16, y + 3.5, 3, 2);
  // Antenne mit roter Lampe
  ctx.strokeStyle = "#7d8590";
  ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.moveTo(x + 12, y - 1); ctx.lineTo(x + 12, y - 6); ctx.stroke();
  ctx.fillStyle = s.phase === "run" && Math.floor(s.t * 4) % 2 ? "#ff6b6b" : "#d13438";
  ctx.beginPath(); ctx.arc(x + 12, y - 7, 2, 0, Math.PI * 2); ctx.fill();
}

/** Postrüstung (Pinguin-Powerup): Brustpanzer mit Posthorn und Helm; blinkt kurz vor dem Ende. */
function drawArmor(ctx: CanvasRenderingContext2D, s: State, x: number, y: number) {
  if (s.shield > 0 && !(s.shield < 1 && Math.floor(s.shield * 10) % 2)) {
    const metal = ctx.createLinearGradient(x, y, x + 24, y + 32);
    metal.addColorStop(0, "#f4f6f8");
    metal.addColorStop(0.5, "#a9b2bd");
    metal.addColorStop(1, "#dfe4ea");
    ctx.fillStyle = metal;
    roundRect(ctx, x + 1, y + 12, 22, 20, 6);
    ctx.fillStyle = "#ffcc00";
    ctx.beginPath(); ctx.arc(x + 12, y + 22, 4.5, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = "#2b2b3a";
    ctx.lineWidth = 1.2;
    ctx.beginPath(); ctx.arc(x + 12, y + 22, 2, 0, Math.PI * 2); ctx.stroke();
    ctx.fillStyle = metal;
    ctx.beginPath(); ctx.arc(x + 13, y + 5, 8.5, Math.PI, 0); ctx.fill();
    ctx.fillRect(x + 4, y + 4, 18, 3);
    ctx.fillStyle = "#ffcc00";
    ctx.fillRect(x + 12, y - 6, 2, 5);
    // Schimmer rundherum
    ctx.strokeStyle = "rgba(255, 204, 0, 0.55)";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.ellipse(x + 12, y + 20, 22, 28, 0, 0, Math.PI * 2); ctx.stroke();
  }
}

function drawDrone(ctx: CanvasRenderingContext2D, th: Thing, t: number, dark: boolean) {
  const x = th.x, y = th.y + Math.sin(t * 5 + th.x * 0.01) * 2;
  ctx.fillStyle = dark ? "#b8c0cc" : "#3d4552";
  ctx.fillRect(x + 2, y + 2, th.w - 4, 3);
  ctx.fillRect(x + 6, y - 1, 2, 4);
  ctx.fillRect(x + th.w - 8, y - 1, 2, 4);
  // Rotoren
  ctx.fillStyle = dark ? "rgba(220,230,240,0.7)" : "rgba(60,70,80,0.55)";
  const spin = Math.abs(Math.sin(t * 40)) * 8 + 3;
  ctx.fillRect(x + 7 - spin, y - 2, spin * 2, 2);
  ctx.fillRect(x + th.w - 7 - spin, y - 2, spin * 2, 2);
  roundRect(ctx, x + 12, y + 4, th.w - 24, 8, 3);
  ctx.fillStyle = th.done ? "#6b6b6b" : "#d13438";
  ctx.beginPath(); ctx.arc(x + th.w / 2, y + 8, 2, 0, Math.PI * 2); ctx.fill();
  // Greifer mit Fracht, solange nichts abgeworfen ist
  if (!th.done) {
    ctx.fillStyle = "#1f6feb";
    ctx.fillRect(x + 13, y + 13, 14, 10);
  }
}

/** Vier Fensterkacheln in den bekannten Farben. */
function drawTiles(ctx: CanvasRenderingContext2D, x: number, y: number, size: number) {
  const g = size * 0.12, q = (size - g) / 2;
  ctx.fillStyle = "#f25022"; ctx.fillRect(x, y, q, q);
  ctx.fillStyle = "#7fba00"; ctx.fillRect(x + q + g, y, q, q);
  ctx.fillStyle = "#00a4ef"; ctx.fillRect(x, y + q + g, q, q);
  ctx.fillStyle = "#ffb900"; ctx.fillRect(x + q + g, y + q + g, q, q);
}

function drawMonitor(ctx: CanvasRenderingContext2D, th: Thing) {
  const x = th.x, y = th.y, tilt = th.vy !== undefined && th.y < GROUND - th.h ? 0.25 : 0.08;
  ctx.save();
  ctx.translate(x + th.w / 2, y + th.h / 2);
  ctx.rotate(-tilt);
  ctx.translate(-th.w / 2, -th.h / 2);
  ctx.fillStyle = "#2b2b2b";
  roundRect(ctx, 0, 0, th.w, th.h - 5, 2);
  ctx.fillRect(th.w / 2 - 3, th.h - 6, 6, 4);
  ctx.fillRect(th.w / 2 - 8, th.h - 2, 16, 2);
  ctx.fillStyle = "#111820";
  ctx.fillRect(2, 2, th.w - 4, th.h - 9);
  drawTiles(ctx, th.w / 2 - 6, 4, 12);
  // Sprung im Glas
  ctx.strokeStyle = "#e6edf5";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(4, 3); ctx.lineTo(11, 9); ctx.lineTo(9, 14); ctx.lineTo(16, 17);
  ctx.moveTo(11, 9); ctx.lineTo(19, 7); ctx.lineTo(26, 12);
  ctx.stroke();
  ctx.restore();
}

function drawBluescreen(ctx: CanvasRenderingContext2D, th: Thing) {
  const x = th.x, y = th.y;
  ctx.fillStyle = "#2b2b2b";
  roundRect(ctx, x, y, th.w, th.h - 5, 2);
  ctx.fillRect(x + th.w / 2 - 3, y + th.h - 6, 6, 4);
  ctx.fillRect(x + th.w / 2 - 8, y + th.h - 2, 16, 2);
  ctx.fillStyle = "#0a5fc2";
  ctx.fillRect(x + 2, y + 2, th.w - 4, th.h - 9);
  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 9px system-ui, sans-serif";
  ctx.textAlign = "left";
  ctx.fillText(":(", x + 4, y + 11);
  ctx.fillRect(x + 4, y + 13, 18, 1.5);
  ctx.fillRect(x + 4, y + 16, 12, 1.5);
}

function drawPenguin(ctx: CanvasRenderingContext2D, th: Thing, t: number, storm = false) {
  const x = th.x, y = th.y + Math.sin(t * 6) * 2;
  const cx = x + th.w / 2;
  // Leuchten, damit man das Powerup erkennt (Strompinguin: blau und knisternd)
  ctx.fillStyle = storm ? "rgba(80, 180, 255, 0.35)" : "rgba(255, 204, 0, 0.25)";
  ctx.beginPath(); ctx.arc(cx, y + 14, 17, 0, Math.PI * 2); ctx.fill();
  if (storm) {
    ctx.strokeStyle = "#bfe6ff"; ctx.lineWidth = 1.5;
    ctx.beginPath();
    for (let i = 0; i < 3; i++) {
      if (Math.floor(t * 10 + i * 2) % 3 === 0) continue;
      const a = i * 2.1 + t * 3, r0 = 13, r1 = 20;
      ctx.moveTo(cx + Math.cos(a) * r0, y + 14 + Math.sin(a) * r0);
      ctx.lineTo(cx + Math.cos(a + 0.25) * (r0 + 4), y + 14 + Math.sin(a + 0.25) * (r0 + 4));
      ctx.lineTo(cx + Math.cos(a) * r1, y + 14 + Math.sin(a) * r1);
    }
    ctx.stroke();
  }
  // Körper
  ctx.fillStyle = storm ? "#0f4fa8" : "#1b1b1f";
  ctx.beginPath(); ctx.ellipse(cx, y + 16, 10, 12, 0, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.arc(cx, y + 6, 7, 0, Math.PI * 2); ctx.fill();
  // Bauch und Gesicht
  ctx.fillStyle = "#f5f2e8";
  ctx.beginPath(); ctx.ellipse(cx, y + 18, 6.5, 8.5, 0, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.ellipse(cx, y + 7, 4.5, 4, 0, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#1b1b1f";
  ctx.fillRect(cx - 3, y + 5, 2, 2);
  ctx.fillRect(cx + 1, y + 5, 2, 2);
  if (storm) {
    // Blitz auf dem Bauch
    ctx.fillStyle = "#ffd400";
    ctx.beginPath(); ctx.moveTo(cx + 1, y + 12); ctx.lineTo(cx - 3, y + 19); ctx.lineTo(cx, y + 19); ctx.lineTo(cx - 1, y + 25); ctx.lineTo(cx + 3, y + 17); ctx.lineTo(cx, y + 17); ctx.closePath(); ctx.fill();
  }
  // Schnabel und Füße
  ctx.fillStyle = "#f5a623";
  ctx.beginPath(); ctx.moveTo(cx - 3, y + 8); ctx.lineTo(cx + 3, y + 8); ctx.lineTo(cx, y + 11); ctx.closePath(); ctx.fill();
  ctx.beginPath(); ctx.ellipse(cx - 5, y + 28, 4, 1.8, 0, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.ellipse(cx + 5, y + 28, 4, 1.8, 0, 0, Math.PI * 2); ctx.fill();
}

/** Symbole für die Stufen-Einblendung: Spielfiguren oder eigene kleine Bilder. */
export type NewsIcon = Kind | "volcano";
export const NEWS: Record<number, { icon: NewsIcon; label: string; hint: string; good?: boolean }[]> = {
  [UNLOCK.senior]: [
    { icon: "senior", label: "Senioren mit Rollator", hint: "werfen den Rollator nach dir" },
    { icon: "tux", label: "Postrüstung", hint: "kurz unverwundbar", good: true },
    { icon: "car", label: "Autos", hint: "parken im Weg, drüberspringen" },
    { icon: "fence", label: "Breite Zäune", hint: "früher abspringen" },
  ],
  [UNLOCK.parcel]: [
    { icon: "pickup", label: "Pakete", hint: "einsammeln und abliefern", good: true },
    { icon: "thief", label: "Diebe", hint: "klauen Briefe, ausweichen" },
    { icon: "manhole", label: "Gullis", hint: "offene Löcher überspringen" },
  ],
  [UNLOCK.chaser]: [
    { icon: "chaser", label: "Verfolger", hint: "kommen von hinten, Warnung beachten" },
    { icon: "fence", label: "Lange Zäune", hint: "Doppelsprung nutzen" },
  ],
  [UNLOCK.drone]: [
    { icon: "drone", label: "Drohnen", hint: "fliegen über dich hinweg" },
    { icon: "monitor", label: "Elektroschrott", hint: "fällt von Drohnen herab" },
    { icon: "car", label: "Fahrende Autos", hint: "kommen dir entgegen" },
  ],
  [UNLOCK.pigeon]: [
    { icon: "pigeon", label: "Tauben", hint: "werfen etwas ab" },
    { icon: "poison", label: "Giftbriefe", hint: "lassen die Welt schwanken" },
    { icon: "heart", label: "Herzen", hint: "fangen für ein Leben mehr", good: true },
  ],
  [UNLOCK.volcano]: [{ icon: "volcano", label: "Vulkan", hint: "raucht schon, bald bricht er aus" }],
  [UNLOCK.lava]: [{ icon: "lava", label: "Lava", hint: "glühende Brocken ausweichen" }],
  [UNLOCK.comet]: [{ icon: "comet", label: "Kometen", hint: "Markierung zeigt den Einschlag, Krater überspringen" }],
  [UNLOCK.robot]: [
    { icon: "robot", label: "Kampfroboter", hint: "nur mit Doppelsprung drüber" },
    { icon: "laser", label: "Laseraugen", hint: "rotes Glühen warnt, springen" },
  ],
  [UNLOCK.quake]: [{ icon: "quake", label: "Erdbeben", hint: "der Boden reißt auf, Spalten überspringen" }],
  [UNLOCK.storm]: [{ icon: "debris", label: "Sturm", hint: "Trümmer fliegen tief (springen) oder hoch (unten bleiben)" }],
  [UNLOCK.iceblock]: [{ icon: "iceblock", label: "Eisblöcke", hint: "frieren dich 2 s ein, kein Sprung möglich" }],
  [UNLOCK.thunder]: [
    { icon: "cloud", label: "Gewitter", hint: "flackernde Wolke warnt, Strompfützen meiden" },
    { icon: "stormtux", label: "Strompinguin", hint: "10 s Blitze gegen Gegner", good: true },
  ],
  [UNLOCK.hail]: [
    { icon: "hail", label: "Hagel", hint: "Schatten am Boden zeigen den Einschlag" },
    { icon: "gift", label: "Geschenke", hint: "einsammeln, bis zu drei", good: true },
    { icon: "santa", label: "Weihnachtsmann", hint: "nimmt Geschenke an, je 3 Punkte", good: true },
  ],
  [UNLOCK.boulder]: [{ icon: "boulder", label: "Felslawine", hint: "rollende Felsen überspringen" }],
  [UNLOCK.sand]: [{ icon: "dust", label: "Sandsturm", hint: "Staubwände nehmen die Sicht" }],
  [UNLOCK.ufo]: [{ icon: "ufo", label: "Ufos", hint: "grünes Leuchten warnt vor dem Strahl" }],
  [UNLOCK.tornado]: [{ icon: "tornado", label: "Tornados", hint: "wirbeln dich weit nach oben" }],
  [UNLOCK.blackhole]: [{ icon: "blackhole", label: "Schwarzes Loch", hint: "schwache Schwerkraft, nicht hineinspringen" }],
};

/** Einblendung je Stufe. In der Endlosrunde steht jeweils eine Katastrophe im Mittelpunkt. */
export function newsFor(level: number): (typeof NEWS)[number] {
  if (!isEndless(level)) return NEWS[level] ?? [];
  if (level === MAX_LEVEL + 1) return [{ icon: "robot", label: "Endlosrunde", hint: "alle Gegner zugleich, jede Stufe schwerer" }];
  const star = featuredKind(level);
  return Object.values(NEWS).flat().filter((n) => n.icon === star).slice(0, 1);
}

const ICON = 28;

/** Einblendung „Stufe n“: je Neuheit Symbol, Name und darunter ein kurzer Hinweis;
 *  bei mehr als zwei Neuheiten in zwei Spalten. */
function drawBanner(ctx: CanvasRenderingContext2D, s: State, pal: Palette, dark: boolean) {
  const left = BANNER_SECS - s.banner;
  ctx.save();
  ctx.globalAlpha = Math.min(1, s.banner * 4, left * 2.5);
  const news = newsFor(s.level);
  const LABEL = "600 14px system-ui, sans-serif", HINT = "12px system-ui, sans-serif";
  const textW = (n: { label: string; hint: string }) => {
    ctx.font = LABEL; const a = ctx.measureText(n.label).width;
    ctx.font = HINT; const b = ctx.measureText(n.hint).width;
    return Math.max(a, b);
  };
  const cols = news.length > 2 ? 2 : Math.max(1, news.length);
  const rows = Math.ceil(news.length / cols);
  const cellW = Math.max(0, ...news.map((n) => ICON + 12 + textW(n)));
  const gapX = 28, cellH = 40;
  const gridW = cols * cellW + (cols - 1) * gapX;
  const pw = Math.max(180, gridW + 40);
  const ph = news.length ? 50 + rows * cellH + 8 : 46;
  const px = (W - pw) / 2, py = 40;
  ctx.fillStyle = dark ? "rgba(20,24,32,0.86)" : "rgba(255,255,255,0.92)";
  roundRect(ctx, px, py, pw, ph, 12);
  ctx.strokeStyle = pal.accent;
  ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.roundRect(px, py, pw, ph, 12); ctx.stroke();
  ctx.textAlign = "center";
  ctx.fillStyle = dark ? "#ffffff" : pal.accent;
  ctx.font = "bold 22px system-ui, sans-serif";
  ctx.fillText(`Stufe ${s.level}`, W / 2, py + 30);
  ctx.textAlign = "left";
  news.forEach((n, i) => {
    const c = i % cols, r = Math.floor(i / cols);
    // Letzte Zeile mit nur einem Eintrag: mittig.
    const inRow = Math.min(cols, news.length - r * cols);
    const rowW = inRow * cellW + (inRow - 1) * gapX;
    const x = (W - rowW) / 2 + c * (cellW + gapX);
    const iy = py + 46 + r * cellH;
    // Heller/dunkler Kreis hinter dem Symbol, damit auch weiße Zäune und schwarze Gullis zu sehen sind.
    // Grünlich: Items und Powerups, rot: Gegner und Hindernisse.
    ctx.fillStyle = n.good ? (dark ? "#2f5a3a" : "#d4f0d6") : (dark ? "#6a2e34" : "#fadadc");
    ctx.beginPath(); ctx.arc(x + ICON / 2, iy + ICON / 2, ICON / 2 + 3, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = n.good ? (dark ? "#6ccb5f" : "#3fae49") : (dark ? "#ff8a94" : "#d13438");
    ctx.lineWidth = 1.5;
    ctx.stroke();
    // Symbol auf den Kreis begrenzen, damit es nicht in die Beschreibung ragt.
    ctx.save();
    ctx.beginPath(); ctx.arc(x + ICON / 2, iy + ICON / 2, ICON / 2 + 2, 0, Math.PI * 2); ctx.clip();
    drawNewsIcon(ctx, n.icon, x, iy, s, dark);
    ctx.restore();
    ctx.fillStyle = n.good ? (dark ? "#7fd873" : "#107c10") : (dark ? "#ff99a4" : "#c42b1c");
    ctx.font = LABEL;
    ctx.fillText(n.label, x + ICON + 12, iy + 11);
    ctx.fillStyle = dark ? "#d0d0d0" : "#4a4a4a";
    ctx.font = HINT;
    ctx.fillText(n.hint, x + ICON + 12, iy + 27);
  });
  ctx.restore();
}

/** Zeichnet das Symbol einer Neuheit in ein Feld von ICON × ICON Pixeln ab (x, y). */
function drawNewsIcon(ctx: CanvasRenderingContext2D, icon: NewsIcon, x: number, y: number, s: State, dark: boolean) {
  ctx.save();
  const sprite = (w: number, h: number, paint: (th: Thing) => void, extra: Partial<Thing> = {}) => {
    const k = Math.min(ICON / w, ICON / h);
    ctx.translate(x + (ICON - w * k) / 2, y + (ICON - h * k) / 2);
    ctx.scale(k, k);
    // Manche Figuren zeichnen bis zum Boden: so tun, als stünden sie darauf.
    ctx.translate(0, h - GROUND);
    paint({ kind: icon as Kind, x: 0, y: GROUND - h, w, h, done: false, vx: 0, ...extra });
  };
  const t = s.t;
  switch (icon) {
    case "senior": sprite(44, 40, (th) => drawSenior(ctx, th, t, dark)); break;
    case "tux": sprite(24, 28, (th) => drawPenguin(ctx, th, t)); break;
    case "stormtux": sprite(24, 28, (th) => drawPenguin(ctx, th, t, true)); break;
    case "car": sprite(74, 34, (th) => drawCar(ctx, th, dark), { coat: 0 }); break;
    case "fence": sprite(48, 30, (th) => drawFence(ctx, th, dark)); break;
    case "pickup": sprite(22, 18, (th) => drawPackage(ctx, 0, th.y, th.w, th.h)); break;
    case "thief": sprite(30, 38, (th) => drawRunner(ctx, th, t, "#2b2b3a", true, dark)); break;
    case "chaser": sprite(30, 40, (th) => drawRunner(ctx, th, t, "#5b6b7f", false, dark)); break;
    case "drone": sprite(40, 16, (th) => drawDrone(ctx, th, t, dark)); break;
    case "monitor": sprite(26, 22, (th) => drawMonitor(ctx, th)); break;
    case "pigeon": sprite(30, 18, (th) => drawPigeon(ctx, th, t)); break;
    case "poison": sprite(20, 14, (th) => drawPoison(ctx, th)); break;
    case "heart": sprite(26, 26, (th) => drawHeart(ctx, { ...th, x: 4, y: th.y + 4, w: 18, h: 16 })); break;
    case "dog": sprite(34, 22, (th) => drawDog(ctx, th, t, dark), { coat: 0 }); break;
    case "manhole": {
      // Offenes Loch mit Leiter, Deckel daneben.
      const cx = x + 13, cy = y + 18;
      ctx.fillStyle = "#111114";
      ctx.beginPath(); ctx.ellipse(cx, cy, 12, 6, 0, 0, Math.PI * 2); ctx.fill();
      ctx.strokeStyle = "#555a63"; ctx.lineWidth = 1.5;
      ctx.beginPath(); ctx.moveTo(cx - 3, cy - 2); ctx.lineTo(cx - 3, cy + 5); ctx.moveTo(cx + 3, cy - 2); ctx.lineTo(cx + 3, cy + 5);
      ctx.moveTo(cx - 3, cy + 1); ctx.lineTo(cx + 3, cy + 1); ctx.stroke();
      ctx.fillStyle = dark ? "#6b6f78" : "#7d828c";
      ctx.beginPath(); ctx.ellipse(x + 26, y + 26, 6, 2.5, -0.2, 0, Math.PI * 2); ctx.fill();
      break;
    }
    case "robot": sprite(ROBOT_W + 20, ROBOT_H + 6, () => drawRobot(ctx, 10, GROUND - ROBOT_H, t, 0)); break;
    case "quake":
      ctx.translate(x + 1, y + 6); ctx.scale(0.42, 0.42); ctx.translate(0, -GROUND);
      ctx.fillStyle = "#8a8580"; ctx.fillRect(-4, GROUND - 2, 70, 4);
      drawQuake(ctx, { kind: "quake", x: 20, y: GROUND, w: 26, h: H - GROUND, done: false, vx: 0 });
      break;
    case "debris": sprite(30, 30, (th) => drawDebris(ctx, { ...th, x: 2, y: th.y + 6, w: 26, h: 18, coat: 2 }, 0)); break;
    case "iceblock": sprite(40, 40, (th) => drawIceBlock(ctx, th)); break;
    case "gift": sprite(20, 20, (th) => drawGift(ctx, th.x, th.y, th.w, th.h, 0)); break;
    case "santa": sprite(SANTA_W, SANTA_H + 14, (th) => drawSanta(ctx, { ...th, y: th.y + 14, h: SANTA_H }, t, false)); break;
    case "cloud":
      sprite(90, 60, (th) => {
        drawCloud(ctx, { ...th, h: 36, done: true }, t);
        drawBolt(ctx, 45, th.y + 34, GROUND, 1);
      });
      break;
    case "hail":
      for (const [hx, hy, r] of [[8, 9, 5], [19, 6, 4], [15, 19, 5.5]]) {
        ctx.fillStyle = "#e8f6ff"; ctx.strokeStyle = "#5f8fb6"; ctx.lineWidth = 1.5;
        ctx.beginPath(); ctx.arc(x + hx, y + hy, r, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
      }
      break;
    case "boulder": sprite(46, 46, (th) => drawBoulder(ctx, th)); break;
    case "dust":
      ctx.strokeStyle = "#a8743a"; ctx.lineWidth = 3; ctx.lineCap = "round";
      for (let i = 0; i < 3; i++) {
        ctx.beginPath(); ctx.moveTo(x + 2 + i * 3, y + 7 + i * 7); ctx.lineTo(x + 22 - i * 2, y + 7 + i * 7);
        ctx.arc(x + 22 - i * 2, y + 4 + i * 7, 3, Math.PI / 2, -Math.PI / 2, true); ctx.stroke();
      }
      break;
    case "ufo": sprite(60, 26, (th) => drawUfo(ctx, { ...th, h: 22 }, 0, 0)); break;
    case "tornado": sprite(80, TORNADO_H, (th) => drawTornado(ctx, { ...th, x: 10, w: 60 }, t)); break;
    case "blackhole": sprite(70, 70, (th) => drawBlackhole(ctx, { ...th, x: 12, y: th.y + 12, w: 46, h: 46 }, t)); break;
    case "laser": {
      ctx.restore(); ctx.save();
      drawBeam(ctx, x + 24, y + 4, x + 4, y + 24, 0.6);
      break;
    }
    case "volcano": {
      ctx.fillStyle = "#4a4040";
      for (let i = 0; i < 3; i++) { ctx.globalAlpha *= 0.85; ctx.beginPath(); ctx.arc(x + 14 - i * 3, y + 7 - i * 3, 3 + i * 1.5, 0, Math.PI * 2); ctx.fill(); }
      ctx.restore(); ctx.save();
      ctx.fillStyle = "#3b2a2a";
      ctx.beginPath(); ctx.moveTo(x, y + ICON); ctx.lineTo(x + 11, y + 10); ctx.lineTo(x + 19, y + 10); ctx.lineTo(x + ICON, y + ICON); ctx.fill();
      break;
    }
    case "lava": {
      ctx.fillStyle = "#2a1a14";
      roundRect(ctx, x, y + 10, ICON, 18, 4);
      const g = ctx.createLinearGradient(0, y + 13, 0, y + 28);
      g.addColorStop(0, "#ffb02e"); g.addColorStop(1, "#d2361a");
      ctx.fillStyle = g;
      roundRect(ctx, x + 3, y + 13, ICON - 6, 12, 3);
      ctx.fillStyle = "#ffe08a";
      ctx.beginPath(); ctx.arc(x + 10, y + 9, 2.5, 0, Math.PI * 2); ctx.arc(x + 20, y + 6, 2, 0, Math.PI * 2); ctx.fill();
      break;
    }
    default: {
      // Komet: Glutbrocken mit Feuerschweif nach oben rechts.
      const cx = x + 10, cy = y + 20;
      const tail = ctx.createLinearGradient(cx, cy, x + ICON, y);
      tail.addColorStop(0, "rgba(255,160,40,0.95)"); tail.addColorStop(1, "rgba(255,60,20,0)");
      ctx.fillStyle = tail;
      ctx.beginPath(); ctx.moveTo(cx - 5, cy + 3); ctx.lineTo(x + ICON, y); ctx.lineTo(cx + 5, cy - 4); ctx.fill();
      ctx.fillStyle = "#5a3a2a";
      ctx.beginPath(); ctx.arc(cx, cy, 7, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = "#ffb02e";
      ctx.beginPath(); ctx.arc(cx - 2, cy + 1, 2.5, 0, Math.PI * 2); ctx.fill();
    }
  }
  ctx.restore();
}

/** Braunes Paket mit Klebeband. */
function drawPackage(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number) {
  ctx.fillStyle = "#b07a3f";
  roundRect(ctx, x, y, w, h, 2);
  ctx.fillStyle = "#e8c58a";
  ctx.fillRect(x + w / 2 - 1.5, y, 3, h);
  ctx.fillStyle = "#7a5228";
  ctx.fillRect(x, y + h - 2, w, 2);
}

function drawParcel(ctx: CanvasRenderingContext2D, th: Thing, pal: Palette, active: boolean) {
  // Paketkasten mit Paket-Symbol; nach dem Zustellen grau mit Häkchen. Ohne Pakete dabei blasser.
  if (!active && !th.done) ctx.globalAlpha = 0.55;
  ctx.fillStyle = th.done ? "#9e9e9e" : "#ffcc00";
  roundRect(ctx, th.x, th.y, th.w, th.h, 4);
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(th.x + 4, th.y + 4, th.w - 8, 2);
  ctx.fillStyle = th.done ? "#e0e0e0" : "#b07a3f";
  ctx.fillRect(th.x + 9, th.y + 14, th.w - 18, 18);
  ctx.fillStyle = th.done ? pal.accent : "#e8c58a";
  ctx.fillRect(th.x + th.w / 2 - 2, th.y + 14, 4, 18);
  ctx.globalAlpha = 1;
}

function drawSenior(ctx: CanvasRenderingContext2D, th: Thing, t: number, dark: boolean) {
  const x = th.x, y = th.y;
  const step = Math.sin(t * 6) * 2;
  // Rollator vorne (links, Laufrichtung zum Spieler), bis er geworfen ist
  if (!th.thrown) drawRollator(ctx, x, y, dark, 0);
  // Person, leicht gebeugt
  ctx.strokeStyle = "#4a4a5a";
  ctx.lineWidth = 4;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(x + 30, y + 28); ctx.lineTo(x + 28 + step, y + 40);
  ctx.moveTo(x + 34, y + 28); ctx.lineTo(x + 36 - step, y + 40);
  ctx.stroke();
  ctx.fillStyle = "#7b5ea7";
  roundRect(ctx, x + 24, y + 12, 16, 18, 5);
  ctx.strokeStyle = "#f2c9a0";
  ctx.lineWidth = 3;
  ctx.beginPath(); ctx.moveTo(x + 26, y + 17); ctx.lineTo(x + 18, y + 15); ctx.stroke();
  // Beschwert sich: roter Kopf, Dampf und erhobene Faust
  const angry = th.angry !== undefined && th.knocked === undefined;
  ctx.fillStyle = angry ? "#e0442f" : "#f2c9a0";
  ctx.beginPath(); ctx.arc(x + 27, y + 7, 6, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#e6e6e6";
  ctx.beginPath(); ctx.arc(x + 28, y + 4, 6, Math.PI, 0); ctx.fill();
  if (angry) {
    ctx.strokeStyle = dark ? "#e6e6e6" : "#9e9e9e";
    ctx.lineWidth = 1.5;
    const puff = (t * 20) % 6;
    ctx.beginPath();
    ctx.moveTo(x + 22, y - 2 - puff); ctx.quadraticCurveTo(x + 19, y - 6 - puff, x + 22, y - 9 - puff);
    ctx.moveTo(x + 33, y - 2 - puff); ctx.quadraticCurveTo(x + 36, y - 6 - puff, x + 33, y - 9 - puff);
    ctx.stroke();
    if (th.thrown) {
      ctx.strokeStyle = "#f2c9a0";
      ctx.lineWidth = 3;
      ctx.beginPath(); ctx.moveTo(x + 26, y + 15); ctx.lineTo(x + 20, y + 4 + Math.sin(t * 18) * 2); ctx.stroke();
    }
  }
}

/** Rollator; dreht sich im Flug um `spin` (Bogenmaß). */
function drawRollator(ctx: CanvasRenderingContext2D, x: number, y: number, dark: boolean, spin: number) {
  if (spin) {
    ctx.save();
    ctx.translate(x + 10, y + 24);
    ctx.rotate(-spin);
    ctx.translate(-(x + 10), -(y + 24));
  }
  ctx.strokeStyle = dark ? "#c0c0c0" : "#6b6b6b";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(x + 2, y + 36); ctx.lineTo(x + 6, y + 14); ctx.lineTo(x + 18, y + 14); ctx.lineTo(x + 18, y + 36);
  ctx.stroke();
  ctx.fillStyle = "#d13438";
  ctx.fillRect(x + 5, y + 20, 13, 6);
  ctx.fillStyle = "#2b2b3a";
  for (const wx of [x + 2, x + 18]) { ctx.beginPath(); ctx.arc(wx, y + 37, 3, 0, Math.PI * 2); ctx.fill(); }
  if (spin) ctx.restore();
}

/** Brieftaube mit Flügelschlag; trägt den Giftbrief, bis sie ihn fallen lässt. */
function drawPigeon(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const x = th.x, y = th.y + Math.sin(t * 7 + th.x * 0.02) * 3;
  const flap = Math.sin(t * 22);
  ctx.fillStyle = "#8f98a8";
  ctx.beginPath(); ctx.ellipse(x + 15, y + 9, 12, 6, 0, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.moveTo(x + 25, y + 8); ctx.lineTo(x + 31, y + 4); ctx.lineTo(x + 31, y + 13); ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#6b7484";
  ctx.beginPath(); ctx.arc(x + 4, y + 6, 5, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#5fa07a";
  ctx.fillRect(x + 4, y + 9, 5, 2);
  ctx.fillStyle = "#e8a33d";
  ctx.beginPath(); ctx.moveTo(x - 1, y + 5); ctx.lineTo(x - 5, y + 7); ctx.lineTo(x - 1, y + 8); ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#1b1b1f";
  ctx.fillRect(x + 2, y + 4, 2, 2);
  // Flügel
  ctx.fillStyle = "#b3bac6";
  ctx.beginPath();
  ctx.moveTo(x + 10, y + 7); ctx.lineTo(x + 22, y + 7); ctx.lineTo(x + 18, y + 7 - flap * 11); ctx.closePath();
  ctx.fill();
  if (!th.done) drawPoison(ctx, { ...th, x: x + 8, y: y + 14, w: 16, h: 11 });
}

/** Herz von der Brieftaube: füllt ein verlorenes Leben wieder auf. */
function drawHeart(ctx: CanvasRenderingContext2D, th: Thing) {
  const cx = th.x + th.w / 2, top = th.y + 2, r = th.w / 4;
  ctx.fillStyle = "#e5484d";
  ctx.beginPath();
  ctx.arc(cx - r, top + r, r, Math.PI, 0);
  ctx.arc(cx + r, top + r, r, Math.PI, 0);
  ctx.lineTo(cx, th.y + th.h + 2);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = "rgba(255,255,255,0.55)";
  ctx.beginPath(); ctx.arc(cx - r * 1.2, top + r * 0.8, r * 0.35, 0, Math.PI * 2); ctx.fill();
}

/** Giftbrief: grünlicher Umschlag mit Totenkopf. */
function drawPoison(ctx: CanvasRenderingContext2D, th: Thing) {
  const { x, y, w, h } = th;
  ctx.fillStyle = "#c8f0b4";
  roundRect(ctx, x, y, w, h, 2);
  ctx.strokeStyle = "#3f7a34";
  ctx.lineWidth = 1;
  ctx.beginPath(); ctx.moveTo(x + 1, y + 1); ctx.lineTo(x + w / 2, y + h * 0.55); ctx.lineTo(x + w - 1, y + 1); ctx.stroke();
  // Totenkopf
  const cx = x + w / 2, cy = y + h * 0.6, r = Math.min(w, h) * 0.3;
  ctx.fillStyle = "#2b2b3a";
  ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.fill();
  ctx.fillRect(cx - r * 0.6, cy + r * 0.6, r * 1.2, r * 0.6);
  ctx.fillStyle = "#c8f0b4";
  ctx.fillRect(cx - r * 0.55, cy - r * 0.25, r * 0.4, r * 0.4);
  ctx.fillRect(cx + r * 0.15, cy - r * 0.25, r * 0.4, r * 0.4);
}

/** Stärke des Gift-Effekts (0 bis 1): blendet in der letzten Sekunde aus. */
export const poisonStrength = (s: State) => Math.min(1, s.poison);

/** Gift-Effekt über der Welt: grüner Schleier, Rauschen und Farbstreifen. */
function drawTrip(ctx: CanvasRenderingContext2D, s: State, trip: number) {
  ctx.save();
  const pulse = 0.5 + 0.5 * Math.sin(s.t * 4);
  const g = ctx.createRadialGradient(W / 2, H / 2, H * 0.2, W / 2, H / 2, W * 0.6);
  g.addColorStop(0, "rgba(80, 200, 90, 0)");
  g.addColorStop(1, `rgba(60, 170, 70, ${(0.25 + 0.15 * pulse) * trip})`);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, W, H);
  // Rauschen
  for (let i = 0; i < 220 * trip; i++) {
    const v = Math.random() > 0.5 ? 255 : 0;
    ctx.fillStyle = `rgba(${v}, ${v}, ${v}, ${0.18 * trip})`;
    ctx.fillRect(Math.random() * W, Math.random() * H, 2, 2);
  }
  // Wandernde Farbstreifen
  for (let i = 0; i < 3; i++) {
    const y = ((s.t * 60 + i * 97) % (H + 40)) - 20;
    ctx.fillStyle = `hsla(${(s.t * 120 + i * 120) % 360}, 90%, 60%, ${0.12 * trip})`;
    ctx.fillRect(0, y, W, 6 + i * 3);
  }
  ctx.restore();
}

/** Läufer: Verfolger (rennt nach rechts) oder Dieb (rennt nach links, mit Maske und Sack). */
function drawRunner(ctx: CanvasRenderingContext2D, th: Thing, t: number, body: string, thief: boolean, dark: boolean) {
  const x = th.x, y = th.y;
  const run = Math.sin(t * 20) * 6;
  const face = thief ? -1 : 1;
  const cx = x + th.w / 2;
  ctx.strokeStyle = dark ? "#9aa3b5" : "#2b2b3a";
  ctx.lineWidth = 4;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(cx - 2, y + 28); ctx.lineTo(cx - 2 + run, y + th.h);
  ctx.moveTo(cx + 2, y + 28); ctx.lineTo(cx + 2 - run, y + th.h);
  ctx.stroke();
  ctx.fillStyle = body;
  roundRect(ctx, cx - 8, y + 11, 16, 19, 5);
  ctx.fillStyle = "#f2c9a0";
  ctx.beginPath(); ctx.arc(cx + face * 2, y + 6, 6, 0, Math.PI * 2); ctx.fill();
  if (thief) {
    ctx.fillStyle = "#111";
    ctx.fillRect(cx - 5, y + 3, 11, 4);
    ctx.fillStyle = "#c8b48a";
    ctx.beginPath(); ctx.arc(cx + 9, y + 16, 6, 0, Math.PI * 2); ctx.fill();
  } else {
    // Verfolger mit Schirmmütze, Arm nach vorn ausgestreckt
    ctx.fillStyle = "#2b2b3a";
    ctx.fillRect(cx - 4, y - 1, 10, 3);
    ctx.fillRect(cx + 4, y + 1, 5, 2);
    ctx.strokeStyle = "#f2c9a0";
    ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(cx + 6, y + 15); ctx.lineTo(cx + 15, y + 13); ctx.stroke();
  }
}

function drawBox(ctx: CanvasRenderingContext2D, th: Thing, pal: Palette) {
  ctx.fillStyle = "#7a6a58";
  ctx.fillRect(th.x + th.w / 2 - 3, th.y + th.h, 6, GROUND - th.y - th.h);
  ctx.fillStyle = th.done ? "#9e9e9e" : "#ffcc00";
  roundRect(ctx, th.x, th.y, th.w, th.h, 5);
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(th.x + 6, th.y + 7, th.w - 12, 3);
  // Fähnchen: oben, sobald zugestellt
  ctx.fillStyle = th.done ? pal.accent : "#d13438";
  if (th.done) ctx.fillRect(th.x + th.w - 2, th.y - 12, 4, 14);
  else ctx.fillRect(th.x + th.w - 2, th.y + 8, 4, 12);
}

/** Fellfarben: braun, schwarz, weiß, beige, gefleckt (weiß mit dunklen Flecken). Je [hell, dunkel]. */
export const DOG_COATS: { fur: [string, string]; head?: [string, string]; ear?: DogEar }[] = [
  { fur: ["#8d5a2b", "#c08a55"], ear: "floppy" },
  { fur: ["#2b2b2b", "#6a6a6a"], ear: "pointy" },
  { fur: ["#e9e5dc", "#e6e2d8"], ear: "floppy" },
  { fur: ["#c9a46a", "#d9bc8a"], ear: "pointy" },
  // Gefleckt: heller Körper, dunkler Kopf.
  { fur: ["#e9e5dc", "#e6e2d8"], head: ["#3a3a3a", "#6a6a6a"], ear: "floppy" },
];

export type DogEar = "floppy" | "pointy";
/** Ohr am Hinterkopf: Schlappohr (hängt nach unten) oder Stehohr (spitz nach oben). */
function drawEar(ctx: CanvasRenderingContext2D, x: number, y: number, head: string, ear: DogEar) {
  const n = parseInt(head.slice(1), 16);
  const lum = (0.299 * (n >> 16) + 0.587 * ((n >> 8) & 255) + 0.114 * (n & 255)) / 255;
  ctx.fillStyle = shade(head, lum < 0.3 ? 0.22 : -0.28);
  if (ear === "floppy") {
    ctx.beginPath(); ctx.roundRect(x + 7, y - 1, 5, 11, [2, 2, 3, 3]); ctx.fill();
  } else {
    ctx.beginPath(); ctx.moveTo(x + 4, y); ctx.lineTo(x + 8, y - 6); ctx.lineTo(x + 11, y + 1); ctx.closePath(); ctx.fill();
  }
}

/** Farbe aufhellen (amount > 0) oder abdunkeln (amount < 0). */
function shade(hex: string, amount: number): string {
  const n = parseInt(hex.slice(1), 16);
  const f = (c: number) => Math.round(amount < 0 ? c * (1 + amount) : c + (255 - c) * amount);
  const r = f(n >> 16), g = f((n >> 8) & 255), b = f(n & 255);
  return "#" + ((1 << 24) | (r << 16) | (g << 8) | b).toString(16).slice(1);
}

function drawDog(ctx: CanvasRenderingContext2D, th: Thing, t: number, dark: boolean) {
  // Bisheriger Hundestil, nur in verschiedenen Fellfarben.
  const growling = th.growl !== undefined && th.vy === undefined && th.leapAt !== undefined;
  const legs = Math.sin(t * (growling ? 30 : 22)) * 3;
  const coat = DOG_COATS[th.coat ?? 0] ?? DOG_COATS[0];
  const fur = coat.fur[dark ? 1 : 0];
  ctx.fillStyle = fur;
  roundRect(ctx, th.x + 4, th.y + 4, 24, 11, 5);
  ctx.fillRect(th.x + 26, th.y + 2, 8, 3);
  ctx.fillRect(th.x + 7 + legs, th.y + 14, 4, 8);
  ctx.fillRect(th.x + 21 - legs, th.y + 14, 4, 8);
  const head = coat.head ? coat.head[dark ? 1 : 0] : fur;
  ctx.fillStyle = head;
  ctx.beginPath(); ctx.arc(th.x + 5, th.y + 5, 7, 0, Math.PI * 2); ctx.fill();
  ctx.fillRect(th.x - 3, th.y + 4, 5, 4);
  drawEar(ctx, th.x, th.y, head, coat.ear ?? "floppy");
  // Auge: bei dunklem Kopf hell, sonst schwarz.
  ctx.fillStyle = th.coat === 1 || coat.head ? "#f2f2f2" : "#000";
  ctx.fillRect(th.x + 2, th.y + 2, 2, 2);
}

function drawFence(ctx: CanvasRenderingContext2D, th: Thing, dark: boolean) {
  ctx.fillStyle = dark ? "#d9d2c5" : "#ffffff";
  ctx.strokeStyle = dark ? "#9a917f" : "#9e9e9e";
  ctx.lineWidth = 1;
  for (let dx = 0; dx < th.w; dx += 10) {
    ctx.beginPath();
    ctx.moveTo(th.x + dx, th.y + 5); ctx.lineTo(th.x + dx + 3, th.y); ctx.lineTo(th.x + dx + 6, th.y + 5);
    ctx.lineTo(th.x + dx + 6, GROUND); ctx.lineTo(th.x + dx, GROUND); ctx.closePath();
    ctx.fill(); ctx.stroke();
  }
  ctx.fillRect(th.x - 2, th.y + 10, th.w + 4, 4);
}

/** Geparktes Auto (Front nach links) mit Fenstern und Rädern. */
function drawCar(ctx: CanvasRenderingContext2D, th: Thing, dark: boolean) {
  const { x, y, w, h } = th;
  const color = CAR_COLORS[th.coat ?? 0] ?? CAR_COLORS[0];
  const van = h >= 44;
  const body = van ? h - 8 : h * 0.55;
  const top = y + h - 8 - body;
  // Kabine
  ctx.fillStyle = color;
  if (van) {
    roundRect(ctx, x + 2, y, w - 4, h - 8, 5);
  } else {
    ctx.beginPath();
    ctx.moveTo(x + w * 0.22, top + 1); ctx.lineTo(x + w * 0.34, y); ctx.lineTo(x + w * 0.78, y); ctx.lineTo(x + w * 0.9, top + 1);
    ctx.closePath(); ctx.fill();
    roundRect(ctx, x, top, w, body, 5);
  }
  // Fenster
  ctx.fillStyle = dark ? "#9fc3e6" : "#cfe6fa";
  if (van) {
    ctx.fillRect(x + 6, y + 5, 14, 12);
    for (let wx = x + 24; wx + 16 < x + w - 6; wx += 20) ctx.fillRect(wx, y + 5, 16, 12);
  } else {
    ctx.beginPath();
    ctx.moveTo(x + w * 0.28, top + 1); ctx.lineTo(x + w * 0.37, y + 3); ctx.lineTo(x + w * 0.54, y + 3); ctx.lineTo(x + w * 0.54, top + 1);
    ctx.closePath(); ctx.fill();
    ctx.beginPath();
    ctx.moveTo(x + w * 0.58, top + 1); ctx.lineTo(x + w * 0.58, y + 3); ctx.lineTo(x + w * 0.76, y + 3); ctx.lineTo(x + w * 0.84, top + 1);
    ctx.closePath(); ctx.fill();
  }
  // Scheinwerfer und Rücklicht
  ctx.fillStyle = "#fff3b0";
  ctx.fillRect(x + 1, y + h - 8 - body * 0.6, 4, 3);
  ctx.fillStyle = "#c4161c";
  ctx.fillRect(x + w - 4, y + h - 8 - body * 0.6, 3, 4);
  // Räder
  for (const cx of [x + w * 0.2, x + w * 0.8]) {
    ctx.fillStyle = "#1b1b1f";
    ctx.beginPath(); ctx.arc(cx, GROUND - 7, 7, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = "#9e9e9e";
    ctx.beginPath(); ctx.arc(cx, GROUND - 7, 3, 0, Math.PI * 2); ctx.fill();
  }
}

/** Große Einblendung über die ganze Breite: dunkles Band, rote Serifenschrift, langsames Heranzoomen. */
export function drawShout(ctx: CanvasRenderingContext2D, text: string, t: number) {
  const fadeIn = 0.25, fadeOut = 0.8;
  const a = t < fadeIn ? t / fadeIn : t > SHOUT_SECS - fadeOut ? Math.max(0, (SHOUT_SECS - t) / fadeOut) : 1;
  const cy = H * 0.46, band = H * 0.34;
  ctx.save();
  ctx.globalAlpha = a;
  const g = ctx.createLinearGradient(0, cy - band / 2, 0, cy + band / 2);
  g.addColorStop(0, "rgba(0,0,0,0)");
  g.addColorStop(0.22, "rgba(0,0,0,0.78)");
  g.addColorStop(0.78, "rgba(0,0,0,0.78)");
  g.addColorStop(1, "rgba(0,0,0,0)");
  ctx.fillStyle = g;
  ctx.fillRect(0, cy - band / 2, W, band);
  const label = text.toUpperCase();
  let size = 54;
  ctx.font = `500 ${size}px Georgia, "Times New Roman", serif`;
  const max = W * 0.86;
  const wide = ctx.measureText(label).width;
  if (wide > max) size = Math.floor((size * max) / wide);
  const zoom = 1 + 0.05 * Math.min(1, t / SHOUT_SECS);
  ctx.translate(W / 2, cy);
  ctx.scale(zoom, zoom);
  ctx.font = `500 ${size}px Georgia, "Times New Roman", serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillStyle = "rgba(150,0,0,0.55)";
  ctx.fillText(label, 0, 2);
  ctx.fillStyle = "#c8141c";
  ctx.fillText(label, 0, 0);
  ctx.restore();
}

/** Kristall-Echse: graue, schuppige Echse (Kopf links) mit blauen Kristallen auf dem Rücken. */
export function drawLizard(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const { x, y } = th;
  const step = Math.sin(t * 40) * 2.5;
  const stone = "#7d8088", dark = "#5b5e66", light = "#9a9da5";
  // Beine (trippeln schnell)
  ctx.fillStyle = dark;
  for (const [lx, ph] of [[x + 10, 1], [x + 18, -1], [x + 26, 1], [x + 33, -1]] as const) {
    ctx.fillRect(lx + step * ph, y + 13, 4, 7);
  }
  // Schwanz nach rechts
  ctx.fillStyle = stone;
  ctx.beginPath(); ctx.moveTo(x + 34, y + 8); ctx.lineTo(x + 48, y + 13 + step * 0.4); ctx.lineTo(x + 34, y + 15); ctx.closePath(); ctx.fill();
  // Körper und Kopf
  ctx.beginPath(); ctx.ellipse(x + 22, y + 10, 16, 8, 0, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.ellipse(x + 6, y + 12, 7, 5, 0.1, 0, Math.PI * 2); ctx.fill();
  // Schuppen
  ctx.fillStyle = light;
  for (const [sx, sy] of [[x + 14, y + 12], [x + 21, y + 14], [x + 28, y + 12], [x + 4, y + 10], [x + 33, y + 10]]) {
    ctx.fillRect(sx, sy, 3, 2);
  }
  // Kristalle auf dem Rücken
  const crystal = (pts: number[], c: string) => {
    ctx.fillStyle = c;
    ctx.beginPath(); ctx.moveTo(pts[0], pts[1]);
    for (let i = 2; i < pts.length; i += 2) ctx.lineTo(pts[i], pts[i + 1]);
    ctx.closePath(); ctx.fill();
  };
  // breiter Kristallblock wie ein Panzer, mit hellen Kanten
  crystal([x + 11, y + 6, x + 14, y - 3, x + 22, y - 6, x + 31, y - 2, x + 34, y + 6], "#1fa8e0");
  crystal([x + 15, y + 4, x + 18, y - 2, x + 24, y - 5, x + 27, y + 3], "#3cc8ff");
  crystal([x + 24, y - 5, x + 26, y - 4, x + 22, y + 2], "#bff0ff");
  crystal([x + 28, y + 5, x + 31, y - 1, x + 33, y + 5], "#3cc8ff");
  // kleiner Kristall am Kopf und Auge
  crystal([x + 5, y + 8, x + 7, y + 5, x + 9, y + 9], "#3cc8ff");
  ctx.fillStyle = "#111";
  ctx.fillRect(x + 2, y + 10, 2, 2);
}

/** Offener Gully: dunkles Loch im Gehweg, der Deckel liegt daneben. */
function drawManhole(ctx: CanvasRenderingContext2D, th: Thing, dark: boolean) {
  const { x, w } = th;
  ctx.fillStyle = "#111114";
  ctx.beginPath(); ctx.ellipse(x + w / 2, GROUND + 4, w / 2, 7, 0, 0, Math.PI * 2); ctx.fill();
  ctx.fillRect(x, GROUND + 4, w, H - GROUND - 4);
  // Leiter
  ctx.strokeStyle = "#555a63";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(x + w * 0.35, GROUND + 6); ctx.lineTo(x + w * 0.35, H);
  ctx.moveTo(x + w * 0.65, GROUND + 6); ctx.lineTo(x + w * 0.65, H);
  for (let yy = GROUND + 12; yy < H; yy += 8) { ctx.moveTo(x + w * 0.35, yy); ctx.lineTo(x + w * 0.65, yy); }
  ctx.stroke();
  // Deckel schräg daneben
  ctx.fillStyle = dark ? "#6b6f78" : "#7d828c";
  ctx.beginPath(); ctx.ellipse(x + w + 10, GROUND - 3, 14, 4, -0.15, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = dark ? "#4d5159" : "#5d626b";
  ctx.lineWidth = 1;
  ctx.beginPath(); ctx.moveTo(x + w, GROUND - 2); ctx.lineTo(x + w + 20, GROUND - 5); ctx.stroke();
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
  ctx.fill();
}

function drawStars(ctx: CanvasRenderingContext2D, s: State) {
  ctx.fillStyle = "#ffffff";
  for (let i = 0; i < 60; i++) {
    const x = (i * 97 + 13) % W - (s.dist * 0.03) % W;
    const y = (i * 53) % (GROUND - 90);
    ctx.globalAlpha = 0.4 + ((i * 7) % 5) / 10 + Math.sin(s.t * 3 + i) * 0.15;
    ctx.fillRect((x + W) % W, y, i % 7 === 0 ? 2 : 1, i % 7 === 0 ? 2 : 1);
  }
  ctx.globalAlpha = 1;
}

/** Vulkan im Hintergrund mit Ausbruch: Glut, Lavaspritzer und Rauch. */
function drawVolcano(ctx: CanvasRenderingContext2D, s: State, erupting: boolean) {
  // Weit hinten: steht fest am Horizont (früher sprang er per Modulo hin und her).
  const cx = W - 170;
  const top = GROUND - 150;
  ctx.fillStyle = "#3b2a2a";
  ctx.beginPath();
  ctx.moveTo(cx - 230, GROUND);
  ctx.lineTo(cx - 34, top);
  ctx.lineTo(cx + 34, top);
  ctx.lineTo(cx + 230, GROUND);
  ctx.fill();
  // Rauchsäule
  for (let i = 0; i < 6; i++) {
    const k = (s.t * 0.4 + i / 6) % 1;
    ctx.globalAlpha = 0.45 * (1 - k);
    ctx.fillStyle = "#4a4040";
    ctx.beginPath();
    ctx.arc(cx + Math.sin(k * 5 + i) * 18 - k * 40, top - 20 - k * 110, 14 + k * 30, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
  // Ausbruch erst ab der Lava-Stufe; vorher raucht er nur.
  if (erupting) {
    // Lavaströme an den Flanken
    ctx.strokeStyle = "#ff6a1a";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.moveTo(cx - 14, top + 2); ctx.lineTo(cx - 40, top + 50); ctx.lineTo(cx - 70, top + 110);
    ctx.moveTo(cx + 12, top + 2); ctx.lineTo(cx + 34, top + 60); ctx.lineTo(cx + 52, top + 130);
    ctx.stroke();
    // Glut am Krater
    const glow = ctx.createRadialGradient(cx, top, 4, cx, top, 70);
    glow.addColorStop(0, "rgba(255,180,60,0.9)");
    glow.addColorStop(1, "rgba(255,80,20,0)");
    ctx.fillStyle = glow;
    ctx.fillRect(cx - 80, top - 80, 160, 120);
    // Lavabrocken fliegen aus dem Krater
    for (let i = 0; i < 7; i++) {
      const k = (s.t * 0.9 + i / 7) % 1;
      const vx = ((i * 37) % 11 - 5) * 14;
      const x = cx + vx * k * 1.6;
      const y = top - 6 - (130 * k - 150 * k * k);
      ctx.fillStyle = k < 0.6 ? "#ffcf4a" : "#ff6a1a";
      ctx.fillRect(x - 2, y - 2, 4, 4);
    }
  }
}

function drawFlames(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, t: number, n = 3, tall = 14) {
  for (let i = 0; i < n; i++) {
    const fx = x - w / 2 + (i + 0.5) * (w / n);
    const fh = tall + Math.sin(t * 9 + i * 2) * 5;
    ctx.fillStyle = i % 2 === 1 ? "#ffcf4a" : "#ff6a1a";
    ctx.beginPath();
    ctx.moveTo(fx - 6, y + 4);
    ctx.quadraticCurveTo(fx - 4, y - fh * 0.5, fx + Math.sin(t * 7 + i) * 3, y - fh);
    ctx.quadraticCurveTo(fx + 5, y - fh * 0.4, fx + 6, y + 4);
    ctx.fill();
  }
}

function drawLava(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  // Grube mit dunklem Rand und brodelnder, glühender Lava.
  ctx.fillStyle = "#2a1a14";
  ctx.fillRect(th.x - 3, th.y, th.w + 6, H - th.y);
  const g = ctx.createLinearGradient(0, th.y + 8, 0, H);
  g.addColorStop(0, "#ffb02e");
  g.addColorStop(1, "#d2361a");
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.moveTo(th.x, th.y + 10);
  for (let x = 0; x <= th.w; x += 6) ctx.lineTo(th.x + x, th.y + 8 + Math.sin(t * 6 + x * 0.4) * 2.5);
  ctx.lineTo(th.x + th.w, H);
  ctx.lineTo(th.x, H);
  ctx.fill();
  // Blasen
  ctx.fillStyle = "#ffe08a";
  for (let i = 0; i < 3; i++) {
    const k = (t * 1.3 + i / 3) % 1;
    ctx.globalAlpha = 1 - k;
    ctx.beginPath();
    ctx.arc(th.x + ((i * 23) % Math.max(10, th.w - 8)) + 6, th.y + 10 - k * 14, 2 + k * 2, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

/** Glühen des Roboterauges: 0 aus, bis 1 kurz vor dem Schuss. */
const robotGlow = (th: Thing, secs = ROBOT_CHARGE) => (th.fired || th.charge === undefined ? 0 : Math.min(1, th.charge / secs));

/** Großer Kampfroboter (ROBOT_W × ROBOT_H) mit Visier; das Auge glüht vor dem Schuss rot auf. */
function drawRobot(ctx: CanvasRenderingContext2D, x: number, y: number, t: number, glow: number) {
  const w = ROBOT_W;
  const rr = (rx: number, ry: number, rw: number, rh: number, r: number) => roundRect(ctx, rx, ry, rw, rh, r);
  ctx.save();
  ctx.fillStyle = "rgba(0,0,0,0.25)";
  ctx.beginPath(); ctx.ellipse(x + w / 2, GROUND + 3, 40, 5, 0, 0, Math.PI * 2); ctx.fill();
  // Beine und Füße
  ctx.fillStyle = "#3b4352"; rr(x + 8, y + 108, 16, 36, 4); rr(x + 40, y + 108, 16, 36, 4);
  ctx.fillStyle = "#23272f"; rr(x + 2, y + 138, 28, 12, 5); rr(x + 34, y + 138, 28, 12, 5);
  // Rumpf mit Warnstreifen
  const g = ctx.createLinearGradient(x, 0, x + w, 0);
  g.addColorStop(0, "#9aa5b8"); g.addColorStop(1, "#5d6779");
  ctx.fillStyle = g; rr(x, y + 44, w, 68, 8);
  ctx.save();
  ctx.beginPath(); ctx.rect(x + 6, y + 96, w - 12, 9); ctx.clip();
  for (let i = -2; i < 10; i++) {
    ctx.fillStyle = i % 2 ? "#1b1b1b" : "#f2c200";
    ctx.beginPath(); ctx.moveTo(x + 6 + i * 8, y + 105); ctx.lineTo(x + 14 + i * 8, y + 96); ctx.lineTo(x + 22 + i * 8, y + 96); ctx.lineTo(x + 14 + i * 8, y + 105); ctx.fill();
  }
  ctx.restore();
  // Brustanzeige: grün, beim Aufladen rot
  ctx.fillStyle = "#1c2230"; rr(x + 14, y + 56, 36, 26, 4);
  ctx.fillStyle = glow > 0 ? "#ff3b2f" : "#3ad16b";
  for (let i = 0; i < 3; i++) rr(x + 19 + i * 10, y + 64 + (i % 2) * 4, 6, 10 - (i % 2) * 4, 1);
  // Arme
  ctx.fillStyle = "#5d6779"; rr(x - 8, y + 50, 12, 52, 5); rr(x + w - 4, y + 50, 12, 52, 5);
  ctx.fillStyle = "#3b4352"; rr(x - 10, y + 98, 16, 12, 4); rr(x + w - 6, y + 98, 16, 12, 4);
  // Kopf und Antenne
  ctx.fillStyle = "#7f8aa0"; rr(x + 10, y + 10, 44, 34, 7);
  ctx.strokeStyle = "#5d6779"; ctx.lineWidth = 3;
  ctx.beginPath(); ctx.moveTo(x + 32, y + 10); ctx.lineTo(x + 32, y - 2); ctx.stroke();
  ctx.fillStyle = Math.floor(t * 4) % 2 ? "#ff3b2f" : "#ffb3ad";
  ctx.beginPath(); ctx.arc(x + 32, y - 4, 4, 0, Math.PI * 2); ctx.fill();
  // Visier mit Auge
  ctx.fillStyle = "#14161c"; rr(x + 14, y + 19, 36, 13, 6);
  if (glow > 0) {
    ctx.save();
    ctx.globalAlpha = 0.35 * glow; ctx.fillStyle = "#ff3b2f";
    ctx.beginPath(); ctx.arc(x + ROBOT_EYE.x, y + ROBOT_EYE.y, 14 + glow * 8, 0, Math.PI * 2); ctx.fill();
    ctx.restore();
    ctx.save();
    ctx.shadowColor = "#ff2a1f"; ctx.shadowBlur = 10 + glow * 26;
    ctx.fillStyle = "#ff3b2f"; rr(x + 16, y + 22, 14, 7, 3);
    ctx.fillStyle = "#fff1ee"; rr(x + 19, y + 24, 8, 3, 1.5);
    ctx.restore();
    drawAlert(ctx, x + ROBOT_EYE.x, y - 22, t);
  } else {
    ctx.fillStyle = "#7a1d18"; rr(x + 16, y + 22, 14, 7, 3);
  }
  ctx.restore();
}

/** Laserstrahl mit Glühen von (x0, y0) nach (x1, y1). */
function drawBeam(ctx: CanvasRenderingContext2D, x0: number, y0: number, x1: number, y1: number, width = 1, green = false) {
  ctx.save();
  ctx.lineCap = "round";
  ctx.shadowColor = green ? "#3dff6e" : "#ff2a1f"; ctx.shadowBlur = 16;
  ctx.strokeStyle = green ? "rgba(60,255,110,0.55)" : "rgba(255,60,40,0.55)"; ctx.lineWidth = 10 * width;
  ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.stroke();
  ctx.strokeStyle = "#fff1ee"; ctx.lineWidth = 3.5 * width;
  ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x1, y1); ctx.stroke();
  ctx.restore();
}

/** Laserschuss im Flug (mit Schweif) oder als glühende Brandstelle am Boden. */
function drawLaser(ctx: CanvasRenderingContext2D, th: Thing, s: State) {
  if (th.impact !== undefined) {
    if (th.impact > 1.2) return;
    ctx.save();
    ctx.fillStyle = "#2a1a14";
    ctx.beginPath(); ctx.ellipse(th.x, GROUND + 3, 16, 4, 0, 0, Math.PI * 2); ctx.fill();
    ctx.globalAlpha = 1 - th.impact / 1.2;
    ctx.shadowColor = "#ff2a1f"; ctx.shadowBlur = 12;
    ctx.fillStyle = "#ff7a3a";
    ctx.beginPath(); ctx.ellipse(th.x, GROUND + 2, 8, 2.5, 0, 0, Math.PI * 2); ctx.fill();
    if (th.impact < 0.25) { ctx.fillStyle = "#ffcf4a"; ctx.beginPath(); ctx.arc(th.x, th.y - 4, 6 + th.impact * 60, 0, Math.PI * 2); ctx.fill(); }
    ctx.restore();
    return;
  }
  // Der Schweif beginnt am Auge und wird höchstens 150 Pixel lang. Er liegt auf der Linie,
  // die der Schuss vom mitlaufenden Roboter aus nimmt: So bleibt er am Auge, solange er
  // herauskommt, statt stehen zu bleiben, während der Roboter weiterstapft.
  const rx = th.bx! - (th.rx ?? 0), ry = th.by!;
  const len = Math.hypot(rx, ry) || 1;
  const tail = Math.min(150, th.flown ?? 0);
  drawBeam(ctx, th.x - (rx / len) * tail, th.y - (ry / len) * tail, th.x, th.y, 1, th.green);
  void s;
}

function drawComet(ctx: CanvasRenderingContext2D, th: Thing, s: State) {
  const cx = th.x + th.w / 2;
  const cy = th.y + th.h / 2;
  if (th.impact !== undefined) {
    // Krater, der weiterbrennt, bis er aus dem Bild ist.
    ctx.fillStyle = "#2a1a14";
    ctx.beginPath(); ctx.ellipse(cx, GROUND + 3, th.w / 2, 5, 0, 0, Math.PI * 2); ctx.fill();
    // Mehr und höhere Flammen bei größeren Kratern.
    drawFlames(ctx, cx, GROUND, th.w * 0.75, s.t * 1.3 + th.x, Math.max(3, Math.round(th.w / 18)), 10 + th.w * 0.12);
    if (th.impact < 0.3) {
      ctx.globalAlpha = 1 - th.impact / 0.3;
      ctx.fillStyle = "#ffcf4a";
      ctx.beginPath(); ctx.arc(cx, GROUND - 6, 10 + th.impact * 120, 0, Math.PI * 2); ctx.fill();
      ctx.globalAlpha = 1;
    }
    return;
  }
  // Warnmarkierung am Einschlagort: so breit wie der spätere Krater, blinkt schneller, je
  // näher der Komet ist.
  const mx = cometTarget(s, th) + th.w / 2;
  const near = 1 - Math.min(1, Math.max(0, (GROUND - th.y) / GROUND));
  const rx = cometCrater(th.w) / 2;
  ctx.fillStyle = "rgba(255,59,47,0.18)";
  ctx.beginPath(); ctx.ellipse(mx, GROUND + 4, rx, 5, 0, 0, Math.PI * 2); ctx.fill();
  if (Math.floor(s.t * (4 + near * 10)) % 2 === 0) {
    ctx.strokeStyle = "#ff3b2f";
    ctx.lineWidth = 2;
    ctx.beginPath(); ctx.ellipse(mx, GROUND + 4, rx, 5, 0, 0, Math.PI * 2); ctx.stroke();
  }
  // Feuerschweif nach oben rechts
  const k = th.w / 22;
  const tail = ctx.createLinearGradient(cx, cy, cx + 70 * k, cy - 120 * k);
  tail.addColorStop(0, "rgba(255,160,40,0.95)");
  tail.addColorStop(1, "rgba(255,60,20,0)");
  ctx.fillStyle = tail;
  ctx.beginPath();
  ctx.moveTo(cx - 9 * k, cy + 4 * k);
  ctx.lineTo(cx + 70 * k, cy - 120 * k);
  ctx.lineTo(cx + 9 * k, cy - 6 * k);
  ctx.fill();
  // Gesteinsbrocken mit Glut
  ctx.fillStyle = "#5a3a2a";
  ctx.beginPath(); ctx.arc(cx, cy, th.w / 2, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#ffb02e";
  ctx.beginPath(); ctx.arc(cx - 3 * k, cy + 2 * k, 4 * k, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.arc(cx + 4 * k, cy - 4 * k, 2.5 * k, 0, Math.PI * 2); ctx.fill();
}

/** Wetter am Himmel: Sturm auf Stufe 12 bis 14, Schnee auf 15 und 16, Sandsturm auf 17, sonst keins; ab 21 reihum. */
export function skyWeather(level: number): "storm" | "snow" | "sand" | null {
  // Endlosrunde: jede Stufe ein anderes Wetter, reihum.
  if (isEndless(level)) return ([null, "storm", "snow", "sand"] as const)[(beyond(level) - 1) % 4];
  if (level >= UNLOCK.storm && level < UNLOCK.hail) return "storm";
  if (level >= UNLOCK.hail && level < UNLOCK.sand) return "snow";
  if (level >= UNLOCK.sand && level < UNLOCK.ufo) return "sand";
  return null;
}

/** Schräger Regen über dem ganzen Bild. */
function drawRain(ctx: CanvasRenderingContext2D, s: State) {
  ctx.save();
  ctx.strokeStyle = "rgba(190,210,240,0.45)";
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let i = 0; i < 70; i++) {
    const x = ((i * 113 + 7) % (W + 60)) - ((s.t * 520 + s.dist * 0.4) % (W + 60));
    const y = ((i * 71) % H + s.t * 640) % H;
    const xx = (x + W + 60) % (W + 60) - 30;
    ctx.moveTo(xx, y); ctx.lineTo(xx - 6, y + 14);
  }
  ctx.stroke();
  ctx.restore();
}

/** Schneeflocken, langsam und leicht schräg. */
function drawSnow(ctx: CanvasRenderingContext2D, s: State) {
  ctx.fillStyle = "rgba(255,255,255,0.85)";
  for (let i = 0; i < 80; i++) {
    const x = ((i * 97 + 31 + Math.sin(s.t * 1.5 + i) * 12 - s.t * 60 - s.dist * 0.15) % (W + 20) + W + 20) % (W + 20) - 10;
    const y = ((i * 53) % H + s.t * (40 + (i % 5) * 12)) % H;
    const r = 1 + (i % 3) * 0.7;
    ctx.beginPath(); ctx.arc(x, y, r, 0, Math.PI * 2); ctx.fill();
  }
}

/** Schneekappe auf dem Vulkan (gleiche Lage wie in drawVolcano). */
function drawSnowCap(ctx: CanvasRenderingContext2D) {
  const cx = W - 170, top = GROUND - 150;
  ctx.fillStyle = "#eef3f8";
  ctx.beginPath();
  ctx.moveTo(cx - 34, top); ctx.lineTo(cx + 34, top); ctx.lineTo(cx + 62, top + 42);
  ctx.lineTo(cx + 40, top + 34); ctx.lineTo(cx + 24, top + 48); ctx.lineTo(cx + 6, top + 32);
  ctx.lineTo(cx - 14, top + 50); ctx.lineTo(cx - 32, top + 34); ctx.lineTo(cx - 62, top + 42);
  ctx.closePath(); ctx.fill();
}

export const GIFT_COLORS = [["#d13438", "#f2c200"], ["#107c10", "#d13438"], ["#0f6cbd", "#f4f4f4"], ["#f2c200", "#d13438"]];

/** Weihnachtsgeschenk mit Schleife. */
function drawGift(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, coat: number) {
  const [box, ribbon] = GIFT_COLORS[coat % GIFT_COLORS.length];
  ctx.fillStyle = box;
  roundRect(ctx, x, y + h * 0.2, w, h * 0.8, 2);
  ctx.fillStyle = ribbon;
  ctx.fillRect(x + w / 2 - w * 0.1, y + h * 0.2, w * 0.2, h * 0.8);
  ctx.fillRect(x, y + h * 0.45, w, h * 0.15);
  ctx.beginPath(); ctx.ellipse(x + w / 2 - w * 0.17, y + h * 0.14, w * 0.17, h * 0.12, -0.5, 0, Math.PI * 2);
  ctx.ellipse(x + w / 2 + w * 0.17, y + h * 0.14, w * 0.17, h * 0.12, 0.5, 0, Math.PI * 2); ctx.fill();
}

/** Elf mit Zipfelmütze; winkt, wenn es Geschenke abzugeben gibt. */
function drawElf(ctx: CanvasRenderingContext2D, x: number, y: number, t: number, wave: boolean) {
  ctx.fillStyle = "#1f7a33"; roundRect(ctx, x - 5, y + 9, 10, 12, 3);
  ctx.fillStyle = "#2b2b3a"; ctx.fillRect(x - 4, y + 20, 3, 5); ctx.fillRect(x + 1, y + 20, 3, 5);
  ctx.fillStyle = "#f2c9a0"; ctx.beginPath(); ctx.arc(x, y + 5, 5, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath(); ctx.moveTo(x - 5, y + 4); ctx.lineTo(x - 9, y + 1); ctx.lineTo(x - 5, y + 6); ctx.fill();
  ctx.fillStyle = "#d13438";
  ctx.beginPath(); ctx.moveTo(x - 6, y + 2); ctx.lineTo(x + 6, y + 2); ctx.lineTo(x + 9, y - 9); ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.arc(x + 9, y - 9, 2, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "#1f7a33"; ctx.lineWidth = 3; ctx.lineCap = "round";
  const a = wave ? Math.sin(t * 10) * 0.6 : 0;
  ctx.beginPath(); ctx.moveTo(x + 4, y + 12); ctx.lineTo(x + 4 + Math.sin(-0.9 + a) * 9, y + 12 - Math.cos(-0.9 + a) * 9); ctx.stroke();
}

/** Weihnachtsmann im Schlitten mit Geschenkesack, davor und dahinter je ein Elf. */
function drawSanta(ctx: CanvasRenderingContext2D, th: Thing, t: number, active: boolean) {
  const x = th.x, y = th.y, b = y + th.h;
  ctx.fillStyle = "rgba(0,0,0,0.2)";
  ctx.beginPath(); ctx.ellipse(x + th.w / 2, b + 2, th.w / 2, 4, 0, 0, Math.PI * 2); ctx.fill();
  // Kufen
  ctx.strokeStyle = "#c8a24a"; ctx.lineWidth = 3;
  ctx.beginPath(); ctx.moveTo(x + 18, b - 2); ctx.lineTo(x + 76, b - 2); ctx.quadraticCurveTo(x + 86, b - 2, x + 84, b - 12); ctx.stroke();
  // Schlitten
  ctx.fillStyle = "#b3202a"; roundRect(ctx, x + 20, b - 24, 58, 18, 6);
  ctx.fillStyle = "#f2c200"; ctx.fillRect(x + 22, b - 14, 54, 2);
  // Sack mit Geschenken
  ctx.fillStyle = "#8a5a2b"; ctx.beginPath(); ctx.ellipse(x + 30, b - 28, 11, 10, 0, 0, Math.PI * 2); ctx.fill();
  drawGift(ctx, x + 22, b - 44, 10, 10, 0); drawGift(ctx, x + 31, b - 42, 9, 9, 2);
  // Weihnachtsmann
  ctx.fillStyle = "#d13438"; roundRect(ctx, x + 46, b - 40, 20, 20, 6);
  ctx.fillStyle = "#f2c9a0"; ctx.beginPath(); ctx.arc(x + 56, b - 44, 6, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#ffffff"; ctx.beginPath(); ctx.ellipse(x + 57, b - 38, 6.5, 6, 0, 0, Math.PI); ctx.fill();
  ctx.fillStyle = "#d13438";
  ctx.beginPath(); ctx.moveTo(x + 49, b - 48); ctx.lineTo(x + 63, b - 48); ctx.lineTo(x + 66, b - 58); ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#ffffff"; ctx.fillRect(x + 48, b - 49, 16, 3);
  ctx.beginPath(); ctx.arc(x + 66, b - 58, 2.5, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#2b2b3a"; ctx.fillRect(x + 58, b - 46, 2, 2);
  // Elfen
  drawElf(ctx, x + 7, b - 25, t, active);
  drawElf(ctx, x + 90, b - 25, t + 1, active);
  if (active) {
    ctx.fillStyle = "#107c10";
    ctx.font = "bold 12px system-ui, sans-serif";
    ctx.textAlign = "center";
    ctx.fillText("Ho ho ho!", x + th.w / 2, y - 18 + Math.sin(t * 5) * 2);
    ctx.textAlign = "left";
  }
}

/** Eisblock; zerspringt in Splitter, wenn man ihn trifft. */
function drawIceBlock(ctx: CanvasRenderingContext2D, th: Thing) {
  if (th.impact !== undefined) {
    const k = Math.min(1, th.impact / 0.5);
    if (k >= 1) return;
    ctx.save();
    ctx.globalAlpha = 1 - k;
    ctx.fillStyle = "#cfeeff";
    for (let i = 0; i < 6; i++) {
      const a = i * 1.05;
      ctx.fillRect(th.x + th.w / 2 + Math.cos(a) * k * 40, th.y + th.h / 2 + Math.sin(a) * k * 30 + k * k * 30, 6, 5);
    }
    ctx.restore();
    return;
  }
  ctx.fillStyle = "rgba(0,0,0,0.2)";
  ctx.beginPath(); ctx.ellipse(th.x + th.w / 2, GROUND + 2, th.w / 2, 3, 0, 0, Math.PI * 2); ctx.fill();
  const g = ctx.createLinearGradient(th.x, th.y, th.x + th.w, th.y + th.h);
  g.addColorStop(0, "#e6f7ff"); g.addColorStop(1, "#7fc4ea");
  ctx.fillStyle = g;
  roundRect(ctx, th.x, th.y, th.w, th.h, 4);
  ctx.strokeStyle = "#5aa9d6"; ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.roundRect(th.x, th.y, th.w, th.h, 4); ctx.stroke();
  ctx.strokeStyle = "rgba(255,255,255,0.9)"; ctx.lineWidth = 2;
  ctx.beginPath(); ctx.moveTo(th.x + 5, th.y + th.h - 8); ctx.lineTo(th.x + 5, th.y + 5); ctx.lineTo(th.x + 14, th.y + 5); ctx.stroke();
  ctx.strokeStyle = "rgba(90,169,214,0.6)"; ctx.lineWidth = 1;
  ctx.beginPath(); ctx.moveTo(th.x + th.w * 0.6, th.y + 4); ctx.lineTo(th.x + th.w * 0.45, th.y + th.h * 0.5); ctx.lineTo(th.x + th.w * 0.7, th.y + th.h - 4); ctx.stroke();
}

/** Eingefroren: Eisklotz um den Postboten. */
function drawFrozen(ctx: CanvasRenderingContext2D, s: State) {
  const blink = s.frozen! < 0.6 && Math.floor(s.frozen! * 10) % 2;
  if (blink) return;
  ctx.save();
  ctx.fillStyle = "rgba(190,230,255,0.55)";
  roundRect(ctx, PX - 8, s.y - 6, PW + 16, PH + 8, 5);
  ctx.strokeStyle = "#7fc4ea"; ctx.lineWidth = 2;
  ctx.beginPath(); ctx.roundRect(PX - 8, s.y - 6, PW + 16, PH + 8, 5); ctx.stroke();
  ctx.strokeStyle = "rgba(255,255,255,0.9)";
  ctx.beginPath(); ctx.moveTo(PX - 4, s.y + 24); ctx.lineTo(PX - 4, s.y - 2); ctx.lineTo(PX + 6, s.y - 2); ctx.stroke();
  ctx.restore();
}

/** Erdspalte: gezackter Riss im Boden mit Geröll an den Rändern. */
function drawQuake(ctx: CanvasRenderingContext2D, th: Thing) {
  ctx.fillStyle = "#14100e";
  ctx.beginPath();
  ctx.moveTo(th.x - 4, GROUND);
  const steps = 6;
  for (let i = 1; i < steps; i++) ctx.lineTo(th.x + (th.w * i) / steps, GROUND + (i % 2 ? 8 : 2));
  ctx.lineTo(th.x + th.w + 4, GROUND);
  ctx.lineTo(th.x + th.w - 6, H);
  ctx.lineTo(th.x + 6, H);
  ctx.closePath();
  ctx.fill();
  // Risse, die in den Gehweg laufen.
  ctx.strokeStyle = "#14100e";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(th.x - 2, GROUND + 4); ctx.lineTo(th.x - 16, GROUND + 12); ctx.lineTo(th.x - 22, GROUND + 26);
  ctx.moveTo(th.x + th.w + 2, GROUND + 5); ctx.lineTo(th.x + th.w + 18, GROUND + 16);
  ctx.stroke();
  // Abgebrochene Platten am Rand.
  ctx.fillStyle = "#8a8580";
  ctx.beginPath(); ctx.moveTo(th.x - 12, GROUND); ctx.lineTo(th.x - 2, GROUND - 7); ctx.lineTo(th.x + 4, GROUND); ctx.fill();
  ctx.beginPath(); ctx.moveTo(th.x + th.w - 4, GROUND); ctx.lineTo(th.x + th.w + 6, GROUND - 5); ctx.lineTo(th.x + th.w + 14, GROUND); ctx.fill();
}

/** Sturmtrümmer: wirbeln um sich selbst (Ast, Mülltonnendeckel oder Verkehrsschild). */
function drawDebris(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  ctx.save();
  ctx.translate(th.x + th.w / 2, th.y + th.h / 2);
  ctx.rotate(t * 9 + th.x * 0.01);
  if (th.coat === 1) {
    ctx.fillStyle = "#4a5560";
    ctx.beginPath(); ctx.ellipse(0, 0, 14, 9, 0, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = "#6b7884"; ctx.fillRect(-4, -2, 8, 4);
  } else if (th.coat === 2) {
    ctx.strokeStyle = "#8a8f98"; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(0, 0); ctx.lineTo(0, 12); ctx.stroke();
    ctx.fillStyle = "#ffffff"; ctx.strokeStyle = "#d13438"; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(0, -12); ctx.lineTo(11, 6); ctx.lineTo(-11, 6); ctx.closePath(); ctx.fill(); ctx.stroke();
  } else {
    ctx.strokeStyle = "#6b4426"; ctx.lineWidth = 4; ctx.lineCap = "round";
    ctx.beginPath(); ctx.moveTo(-14, 2); ctx.lineTo(14, -2); ctx.moveTo(2, 0); ctx.lineTo(8, -9); ctx.moveTo(-5, 1); ctx.lineTo(-9, 9); ctx.stroke();
    ctx.fillStyle = "#3f8a3a";
    ctx.beginPath(); ctx.arc(9, -10, 4, 0, Math.PI * 2); ctx.arc(-10, 10, 3.5, 0, Math.PI * 2); ctx.arc(14, -2, 3, 0, Math.PI * 2); ctx.fill();
  }
  ctx.restore();
  // Windlinien hinter den Trümmern.
  ctx.strokeStyle = "rgba(220,230,245,0.6)"; ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.moveTo(th.x + th.w + 6, th.y + 4); ctx.lineTo(th.x + th.w + 30, th.y + 4);
  ctx.moveTo(th.x + th.w + 10, th.y + th.h - 3); ctx.lineTo(th.x + th.w + 40, th.y + th.h - 3);
  ctx.stroke();
}

/** Gewitterwolke; flackert vor dem Einschlag. */
function drawCloud(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const warn = !th.done && th.x + th.w / 2 <= th.strikeAt! + CLOUD_WARN;
  const flash = warn && Math.floor(t * 14) % 2 === 0;
  ctx.fillStyle = flash ? "#c9d2e6" : "#3a4252";
  const x = th.x, y = th.y;
  ctx.beginPath();
  ctx.arc(x + 22, y + 22, 16, 0, Math.PI * 2);
  ctx.arc(x + 44, y + 14, 20, 0, Math.PI * 2);
  ctx.arc(x + 68, y + 22, 16, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillRect(x + 22, y + 22, 46, 14);
  ctx.fillStyle = flash ? "#a9b4cc" : "#2b313d";
  ctx.fillRect(x + 12, y + 30, 66, 6);
  if (warn) drawAlert(ctx, x + th.w / 2, y + th.h + 14, t);
}

/** Zickzack-Blitz von oben nach unten. */
function drawBolt(ctx: CanvasRenderingContext2D, x: number, y0: number, y1: number, alpha: number) {
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.shadowColor = "#bcd4ff"; ctx.shadowBlur = 18;
  ctx.strokeStyle = "#ffffff"; ctx.lineWidth = 4; ctx.lineJoin = "miter";
  ctx.beginPath();
  ctx.moveTo(x, y0);
  const n = 6;
  for (let i = 1; i <= n; i++) ctx.lineTo(x + (i === n ? 0 : i % 2 ? 12 : -10), y0 + ((y1 - y0) * i) / n);
  ctx.stroke();
  ctx.strokeStyle = "#ffe14a"; ctx.lineWidth = 1.5; ctx.stroke();
  ctx.restore();
}

/** Strompfütze nach dem Blitz, mit Funken. Direkt nach dem Einschlag noch mit Blitz. */
function drawScorch(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const cx = th.x + th.w / 2;
  const age = th.impact ?? 1;
  if (age < 0.25) drawBolt(ctx, cx, th.by ?? 50, GROUND, 1 - age / 0.25);
  ctx.fillStyle = "#1e3a66";
  ctx.beginPath(); ctx.ellipse(cx, GROUND + 4, th.w / 2, 6, 0, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "rgba(110,190,255,0.55)";
  ctx.beginPath(); ctx.ellipse(cx, GROUND + 3, th.w / 2 - 5, 3.5, 0, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "#ffe14a"; ctx.lineWidth = 1.5;
  ctx.beginPath();
  for (let i = 0; i < 3; i++) {
    if (Math.floor(t * 12 + i) % 3 === 0) continue;
    const sx = th.x + 8 + ((i * 17) % (th.w - 14));
    ctx.moveTo(sx, GROUND + 2); ctx.lineTo(sx + 3, GROUND - 6); ctx.lineTo(sx - 1, GROUND - 9); ctx.lineTo(sx + 2, GROUND - 16);
  }
  ctx.stroke();
}

/** Hagelkorn mit Schatten am Boden; zerspringt beim Aufprall. */
function drawHail(ctx: CanvasRenderingContext2D, th: Thing) {
  const cx = th.x + th.w / 2;
  if (th.impact !== undefined) {
    ctx.globalAlpha = Math.max(0, 1 - th.impact / 0.4);
    ctx.fillStyle = "#dff3ff";
    for (let i = 0; i < 4; i++) ctx.fillRect(cx - 8 + i * 5, GROUND - 3 - (i % 2) * 4 - th.impact * 20, 3, 3);
    ctx.globalAlpha = 1;
    return;
  }
  // Schatten: wird dunkler und größer, je näher das Korn kommt.
  const near = Math.min(1, Math.max(0, (th.y + 140) / (GROUND + 140)));
  ctx.fillStyle = `rgba(0,0,0,${0.15 + near * 0.35})`;
  ctx.beginPath(); ctx.ellipse(cx, GROUND + 3, 4 + near * th.w * 0.6, 2.5, 0, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "rgba(220,240,255,0.35)";
  ctx.fillRect(cx - 1, th.y - 18, 2, 16);
  ctx.fillStyle = "#e8f6ff";
  ctx.strokeStyle = "#8fb6d6"; ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.arc(cx, th.y + th.h / 2, th.w / 2, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
  ctx.fillStyle = "#ffffff";
  ctx.beginPath(); ctx.arc(cx - th.w * 0.15, th.y + th.h * 0.35, th.w * 0.15, 0, Math.PI * 2); ctx.fill();
}

/** Rollender Felsbrocken. */
function drawBoulder(ctx: CanvasRenderingContext2D, th: Thing) {
  const r = th.w / 2, cx = th.x + r, cy = th.y + r;
  ctx.fillStyle = "rgba(0,0,0,0.25)";
  ctx.beginPath(); ctx.ellipse(cx, GROUND + 2, r * 0.9, 4, 0, 0, Math.PI * 2); ctx.fill();
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(th.x / r);
  ctx.fillStyle = "#7a6a5c";
  ctx.beginPath();
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * Math.PI * 2, k = r * (0.88 + ((i * 7) % 3) * 0.06);
    if (i === 0) ctx.moveTo(Math.cos(a) * k, Math.sin(a) * k); else ctx.lineTo(Math.cos(a) * k, Math.sin(a) * k);
  }
  ctx.closePath(); ctx.fill();
  ctx.fillStyle = "#5a4c40";
  ctx.beginPath(); ctx.arc(-r * 0.3, r * 0.2, r * 0.22, 0, Math.PI * 2); ctx.arc(r * 0.35, -r * 0.3, r * 0.15, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "#4a3e34"; ctx.lineWidth = 2;
  ctx.beginPath(); ctx.moveTo(-r * 0.1, -r * 0.7); ctx.lineTo(r * 0.1, -r * 0.2); ctx.lineTo(-r * 0.05, r * 0.1); ctx.stroke();
  ctx.restore();
  // Staub hinter dem Brocken
  ctx.fillStyle = "rgba(160,140,120,0.4)";
  for (let i = 0; i < 3; i++) { ctx.beginPath(); ctx.arc(th.x + th.w + 8 + i * 10, GROUND - 4 - i * 3, 5 + i * 2, 0, Math.PI * 2); ctx.fill(); }
}

/** Staubwand im Sandsturm: weiche Ränder, wirbelnde Körner, kaum Durchsicht. */
function drawDust(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  ctx.save();
  const g = ctx.createLinearGradient(th.x, 0, th.x + th.w, 0);
  g.addColorStop(0, "rgba(190,140,80,0)");
  g.addColorStop(0.08, "rgba(190,140,80,0.72)");
  g.addColorStop(0.92, "rgba(190,140,80,0.72)");
  g.addColorStop(1, "rgba(190,140,80,0)");
  ctx.fillStyle = g;
  ctx.fillRect(th.x, 0, th.w, H);
  ctx.fillStyle = "rgba(120,80,40,0.55)";
  for (let i = 0; i < 110; i++) {
    const x = th.x + ((i * 53 + t * 300) % th.w);
    const y = (i * 37 + Math.sin(t * 3 + i) * 14) % GROUND;
    ctx.fillRect(x, y, 3, 2);
  }
  ctx.restore();
}

/** Ufo mit Kuppel und Lichtern; leuchtet vor dem Schuss grün. */
function drawUfo(ctx: CanvasRenderingContext2D, th: Thing, t: number, glow: number) {
  const cx = th.x + th.w / 2, y = th.y + Math.sin(t * 3 + th.x * 0.02) * 3;
  if (glow > 0) {
    ctx.save();
    ctx.globalAlpha = 0.25 + glow * 0.35;
    const cone = ctx.createLinearGradient(0, y + th.h, 0, GROUND);
    cone.addColorStop(0, "rgba(80,255,120,0.9)"); cone.addColorStop(1, "rgba(80,255,120,0)");
    ctx.fillStyle = cone;
    ctx.beginPath(); ctx.moveTo(cx - 10, y + th.h); ctx.lineTo(cx + 10, y + th.h); ctx.lineTo(cx + 40, GROUND); ctx.lineTo(cx - 40, GROUND); ctx.fill();
    ctx.restore();
    drawAlert(ctx, cx, y - 22, t);
  }
  ctx.fillStyle = "rgba(160,240,255,0.85)";
  ctx.beginPath(); ctx.ellipse(cx, y + 8, 14, 11, 0, Math.PI, 0); ctx.fill();
  ctx.fillStyle = "#3dbb5a";
  ctx.beginPath(); ctx.arc(cx, y + 4, 4, 0, Math.PI * 2); ctx.fill();
  const g = ctx.createLinearGradient(0, y + 6, 0, y + th.h);
  g.addColorStop(0, "#c8ced8"); g.addColorStop(1, "#6b7380");
  ctx.fillStyle = g;
  ctx.beginPath(); ctx.ellipse(cx, y + 13, th.w / 2, 8, 0, 0, Math.PI * 2); ctx.fill();
  for (let i = 0; i < 5; i++) {
    ctx.fillStyle = (Math.floor(t * 6) + i) % 2 ? "#ffd34a" : "#ff6b6b";
    ctx.beginPath(); ctx.arc(cx - 20 + i * 10, y + 14, 2.2, 0, Math.PI * 2); ctx.fill();
  }
  ctx.fillStyle = glow > 0 ? "#3dff6e" : "#2e3540";
  ctx.beginPath(); ctx.ellipse(cx, y + 20, 9, 3, 0, 0, Math.PI * 2); ctx.fill();
}

/** Tornado: Trichter aus wirbelnden Ringen mit herumfliegendem Kleinkram. */
function drawTornado(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const cx = th.x + th.w / 2;
  ctx.save();
  for (let i = 0; i < 14; i++) {
    const k = i / 13;
    const y = th.y + k * th.h;
    const r = 34 * (1 - k) + 6;
    const sway = Math.sin(t * 4 + k * 4) * 8 * (1 - k * 0.5);
    ctx.strokeStyle = `rgba(${110 + i * 4},${115 + i * 4},${125 + i * 3},${0.55 + k * 0.3})`;
    ctx.lineWidth = 5;
    ctx.beginPath(); ctx.ellipse(cx + sway, y, r, 5, 0, 0, Math.PI * 2); ctx.stroke();
  }
  ctx.fillStyle = "#6b4426";
  for (let i = 0; i < 4; i++) {
    const a = t * 6 + i * 1.6;
    const k = ((i * 0.27 + t * 0.3) % 1);
    ctx.fillRect(cx + Math.cos(a) * (36 * (1 - k) + 8), th.y + k * th.h, 5, 3);
  }
  ctx.fillStyle = "rgba(140,130,120,0.45)";
  ctx.beginPath(); ctx.ellipse(cx, GROUND, 26, 6, 0, 0, Math.PI * 2); ctx.fill();
  ctx.restore();
}

/** Vom Blitz getroffen: kurzer blauer Blitz, dann weg. */
function drawZapped(ctx: CanvasRenderingContext2D, th: Thing) {
  const k = Math.max(0, 1 - th.zapped! / 0.35);
  ctx.save();
  ctx.globalAlpha = k;
  ctx.fillStyle = "#bfe6ff";
  ctx.beginPath(); ctx.arc(th.x + th.w / 2, th.y + th.h / 2, Math.max(th.w, th.h) * (0.4 + (1 - k) * 0.5), 0, Math.PI * 2); ctx.fill();
  ctx.restore();
}

/** Blauer Schimmer um den Postboten, solange die Blitzkraft wirkt. */
function drawZapAura(ctx: CanvasRenderingContext2D, s: State) {
  const blink = s.zap! < 2 && Math.floor(s.zap! * 10) % 2;
  if (blink) return;
  ctx.save();
  // Leuchten als breiter, durchsichtiger Strich: shadowBlur ist auf vielen Rechnern zu langsam.
  ctx.strokeStyle = "rgba(79,180,255,0.25)";
  ctx.lineWidth = 7;
  ctx.beginPath(); ctx.ellipse(PX + 12, s.y + 20, 20, 26, 0, 0, Math.PI * 2); ctx.stroke();
  ctx.strokeStyle = "rgba(79,180,255,0.8)";
  ctx.lineWidth = 2;
  ctx.stroke();
  ctx.strokeStyle = "#e6f6ff"; ctx.lineWidth = 1.5;
  ctx.beginPath();
  for (let i = 0; i < 2; i++) {
    const a = s.t * 9 + i * Math.PI;
    const x = PX + 12 + Math.cos(a) * 20, y = s.y + 20 + Math.sin(a) * 26;
    ctx.moveTo(x, y); ctx.lineTo(x + 5, y - 4); ctx.lineTo(x + 2, y - 8);
  }
  ctx.stroke();
  ctx.restore();
}

/** Zuckender Blitz vom Postboten zum getroffenen Gegner. */
function drawZapBolt(ctx: CanvasRenderingContext2D, x0: number, y0: number, x1: number, y1: number, alpha: number, t: number) {
  ctx.save();
  ctx.globalAlpha = Math.max(0, alpha);
  ctx.lineJoin = "round";
  ctx.beginPath(); ctx.moveTo(x0, y0);
  const n = 7;
  for (let i = 1; i < n; i++) {
    const k = i / n;
    ctx.lineTo(x0 + (x1 - x0) * k + Math.sin(t * 40 + i * 2.3) * 4, y0 + (y1 - y0) * k + Math.cos(t * 37 + i * 1.7) * 9);
  }
  ctx.lineTo(x1, y1);
  ctx.strokeStyle = "rgba(79,180,255,0.35)"; ctx.lineWidth = 9; ctx.stroke();
  ctx.strokeStyle = "#e6f6ff"; ctx.lineWidth = 3; ctx.stroke();
  ctx.strokeStyle = "#4fb4ff"; ctx.lineWidth = 1.2; ctx.stroke();
  ctx.restore();
}

/** Wirbel über dem ganzen Bild, nachdem der Tornado zugeschlagen hat. */
function drawSwirl(ctx: CanvasRenderingContext2D, s: State, k: number) {
  ctx.save();
  ctx.translate(W / 2, H / 2);
  ctx.rotate(s.t * 5);
  ctx.lineWidth = 6;
  ctx.lineCap = "round";
  for (let i = 0; i < 4; i++) {
    ctx.strokeStyle = `rgba(200,205,215,${0.35 * k})`;
    ctx.beginPath();
    ctx.arc(0, 0, 90 + i * 70, (i * Math.PI) / 2, (i * Math.PI) / 2 + 1.6);
    ctx.stroke();
  }
  ctx.restore();
}

/** Schwarzes Loch mit leuchtender Akkretionsscheibe. */
function drawBlackhole(ctx: CanvasRenderingContext2D, th: Thing, t: number) {
  const cx = th.x + th.w / 2, cy = th.y + th.h / 2, r = th.w / 2;
  ctx.save();
  const halo = ctx.createRadialGradient(cx, cy, r * 0.4, cx, cy, r * 2.2);
  halo.addColorStop(0, "rgba(180,120,255,0.55)"); halo.addColorStop(1, "rgba(80,40,160,0)");
  ctx.fillStyle = halo;
  ctx.beginPath(); ctx.arc(cx, cy, r * 2.2, 0, Math.PI * 2); ctx.fill();
  ctx.translate(cx, cy);
  ctx.rotate(-0.35);
  for (let i = 0; i < 3; i++) {
    ctx.strokeStyle = ["#ffb347", "#ff6aa8", "#b47bff"][i];
    ctx.lineWidth = 3 - i * 0.6;
    ctx.setLineDash([10, 6]);
    ctx.lineDashOffset = -t * 60 * (i + 1);
    ctx.beginPath(); ctx.ellipse(0, 0, r * (1.5 + i * 0.25), r * (0.42 + i * 0.08), 0, 0, Math.PI * 2); ctx.stroke();
  }
  ctx.setLineDash([]);
  ctx.fillStyle = "#000000";
  ctx.beginPath(); ctx.arc(0, 0, r * 0.75, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = "rgba(255,220,180,0.8)"; ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.arc(0, 0, r * 0.78, 0, Math.PI * 2); ctx.stroke();
  ctx.restore();
}

/** Berechnete CSS-Farbe („rgb(…)“, „color(srgb …)“ oder „#rrggbb“) als „#rrggbb“. */
export function toHex(color: string): string | null {
  const c = color.trim();
  if (/^#[0-9a-f]{6}$/i.test(c)) return c.toLowerCase();
  let parts: number[] | null = null;
  const rgb = c.match(/^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)/i);
  if (rgb) parts = rgb.slice(1, 4).map(Number);
  const srgb = c.match(/^color\(srgb\s+([\d.e-]+)\s+([\d.e-]+)\s+([\d.e-]+)/i);
  if (srgb) parts = srgb.slice(1, 4).map((v) => Number(v) * 255);
  if (!parts || parts.some((v) => !Number.isFinite(v))) return null;
  return "#" + parts.map((v) => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, "0")).join("");
}

function isDark(color: string) {
  const m = color.match(/^#([0-9a-f]{6})$/i);
  if (!m) return false;
  const n = parseInt(m[1], 16);
  return ((n >> 16) * 299 + ((n >> 8) & 255) * 587 + (n & 255) * 114) / 1000 < 128;
}

/** Erkennt die geheime Eingabe „post“ oder den Konami-Code. */
export function secretWatcher(onFound: () => void) {
  const konami = ["ArrowUp", "ArrowUp", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a"];
  let typed = "";
  let k = 0;
  return (e: KeyboardEvent) => {
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    k = key === konami[k] ? k + 1 : key === konami[0] ? 1 : 0;
    typed = (typed + (key.length === 1 ? key : " ")).slice(-12);
    if (k === konami.length || typed.endsWith("briefkarsten")) {
      k = 0;
      typed = "";
      onFound();
    }
  };
}
