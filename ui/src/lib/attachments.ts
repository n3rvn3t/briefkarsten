/** Dateiendungen, die Programme, Skripte oder Makros sein können. Solche Anhänge lassen sich nur
 *  speichern. Muss zu `RISKY` in `src-tauri/src/lib.rs` passen (dort vergleicht ein Test beide). */
const RISKY = "exe com bat cmd scr pif cpl js jse vbs vbe wsf wsh wsc ps1 psm1 hta jar jnlp dll ocx sh run appimage desktop app command py pyw msi msp mst msix msixbundle appx appxbundle appinstaller application deb rpm flatpakref dmg pkg iso img vhd vhdx lnk url website webloc reg inf scf chm msc settingcontent-ms library-ms search-ms diagcab theme themepack docm dotm xlsm xltm xlam xlsb xll pptm potm ppam ppsm sldm one iqy slk";
const RISKY_EXT = new Set(RISKY.split(" "));

/** Kann der Anhang ein Programm sein? Punkte und Leerzeichen am Ende ignoriert Windows. */
export function isRisky(name: string): boolean {
  const clean = name.replace(/[.\s]+$/, "");
  const dot = clean.lastIndexOf(".");
  return dot >= 0 && RISKY_EXT.has(clean.slice(dot + 1).toLowerCase());
}
