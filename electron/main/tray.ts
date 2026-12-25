// Tray: Workstation's icon while it runs. A click shows the window; its menu opens or quits the app.

import { Menu, nativeImage, Tray } from "electron";
import largeIcon from "../../build/tray@2x.png?asset";
import icon from "../../build/tray.png?asset";
import { bringForward, quit } from "./window";

// Kept for as long as the app runs: a collected Tray takes its icon away.
let tray: Tray | null = null;

/** Adds the tray icon. */
export function addTray(): void {
  const image = nativeImage.createFromPath(icon);
  image.addRepresentation({ scaleFactor: 2, buffer: nativeImage.createFromPath(largeIcon).toPNG() });
  tray = new Tray(image);
  tray.setToolTip("Workstation");
  const menu = Menu.buildFromTemplate([
    { label: "Open Workstation", click: bringForward },
    { label: "Quit Workstation", click: quit },
  ]);
  // Linux shows only a menu set ahead; elsewhere a set menu would take the left click too.
  if (process.platform === "linux") tray.setContextMenu(menu);
  else tray.on("right-click", () => tray?.popUpContextMenu(menu));
  tray.on("click", bringForward);
}
