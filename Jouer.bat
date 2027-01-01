@echo off
cd /d "%~dp0"
rem Demarre le serveur, puis le jeu ; arrete le serveur a la fermeture du jeu.
powershell -NoProfile -Command "$s = Start-Process .\serveur.exe -WindowStyle Minimized -PassThru; Start-Sleep -Seconds 1; Start-Process .\mon-jeu-dragon.exe -Wait; Stop-Process -Id $s.Id -ErrorAction SilentlyContinue"
