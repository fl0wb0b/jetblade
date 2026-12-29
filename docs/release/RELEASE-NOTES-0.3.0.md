**Mehrspieler, neue Welten und Sound** · zusammen übers Netz fahren, alle Gleiter und Karten neu gebaut, dazu neues Licht, neuer Ton, leuchtende Angriffe und ein neuer Abräumer.

![Start und Rennen](https://raw.githubusercontent.com/fl0wb0b/jetblade/v0.3.0/docs/rennen.jpg)

- **Mehrspieler (neu, noch in Erprobung):** Bis zu acht Spieler fahren im Heimnetz oder übers Internet, ohne Server und Konto. Einer erstellt die Lobby, die anderen treten per IP-Adresse bei. Alle brauchen diese Version. Die Anleitung steht in der [README](https://github.com/fl0wb0b/jetblade/blob/v0.3.0/README.md#mehrspieler-über-netzwerk-und-internet).
- **Gleiter:** Alle 30 sind neu modelliert, mit Lufteinlässen, Klappen, Startnummern und fünf Ausstattungen je Grundform.
- **Karten:** Jede der zwölf Strecken hat ein eigenes Wahrzeichen und eine neue Kulisse. Die Streckenverläufe sind gleich geblieben.
- **Licht und Oberflächen:** weite Schatten, Sonnenstrahlen und echte Struktur auf Fahrbahn, Fels und Eis.
- **Effekte:** stärkere Triebwerke, Druckwelle beim Boost, Funken, Rauch und Explosionen. Schnee, Sand und Regen ziehen am Fahrer vorbei.
- **Start und Anzeigen:** Ampel mit fünf Lampen, Energie mit Marken je Boost, Abstand zum Vorder- und Hintermann, Warnpfeile für Gegner im Rücken.
- **Abräumer:** Der Letzte gewinnt. 30 Gleiter, niemand kommt zurück, eine Rangliste zählt mit. Jeder Rausgekickte bringt Zeit auf deine Uhr, in einer Serie das Doppelte.
- **Angriffe:** Die Luftbremse fährt links oder rechts eine rote Klinge aus und macht dort Schaden, der Drehangriff zieht einen violetten Ring um den Gleiter.
- **Ton:** Tunnel und Röhren hallen, das Triebwerk hat einen hörbaren Brenner, Wandkontakte klingen je nach Wucht anders.
- **KI:** überholt sauberer, nutzt Windschatten und Boost gezielt, hat gute und schlechte Phasen und macht Fehler, auf Novize öfter als auf Meister.
- **Tuning-Regler:** Beschleunigung lohnt sich nach Start, Kurven und Treffern mehr, Höchsttempo etwas weniger.

![Die zwölf Strecken](https://raw.githubusercontent.com/fl0wb0b/jetblade/v0.3.0/docs/strecken.jpg)

Alle Änderungen stehen im [Changelog](https://github.com/fl0wb0b/jetblade/blob/v0.3.0/CHANGELOG.md), bekannte Punkte unter [Einschränkungen](https://github.com/fl0wb0b/jetblade/blob/v0.3.0/docs/release/EINSCHRAENKUNGEN.md).

## Installation

- **Windows** (10 oder 11, 64 Bit): `Jetblade-windows.zip` entpacken, `Jetblade.exe` doppelklicken. Bei der Warnung „Weitere Informationen“, dann „Trotzdem ausführen“.
- **Mac** (ab macOS 11, Apple Silicon und Intel): `Jetblade-mac.zip` öffnen, `Jetblade.app` starten. Beim ersten Mal in den Systemeinstellungen unter „Datenschutz & Sicherheit“ auf „Dennoch öffnen“ klicken.
- **Linux** (x64, ab glibc 2.35, X11 oder Wayland): `tar -xzf Jetblade-linux.tar.gz`, dann `./Jetblade-linux/jetblade`. Benötigt `libasound2` und `libudev1`.

Bestzeiten und Einstellungen bleiben erhalten. Sichere den Spielstand trotzdem vor dem ersten Start. Die neue Grafik braucht mehr Leistung. Falls es ruckelt, senke in den Optionen die Grafikstufe. Die Warnungen erscheinen, weil das Spiel nicht signiert ist. Alle Pakete wurden automatisch gebaut und getestet, aber noch nicht auf echten Geräten abgenommen. Prüfsummen stehen in `SHA256SUMS.txt`.

**Fl0wb0b & HWK**
