#!/usr/bin/env python3
"""Test zasobnika VizRS AppManagera na Linuksie (PLAN-appmanager E3), w osobnej sesji D-Bus i na ekranie wirtualnym:

  dbus-run-session -- xvfb-run -a tools/tray-test.py ŚCIEŻKA/vizrs-appmanager

Udaje pulpit z zasobnikiem (org.kde.StatusNotifierWatcher), uruchamia `--tray-test` i sprawdza menu ikony odczytane
przez D-Bus, chowanie i ponowne otwarcie okna, a przy schowanym oknie – drugi start (ma oddać okno pierwszemu).
Wymaga python3-dbus i python3-gi. Ustawienia w katalogu tymczasowym.
"""
import os
import subprocess
import sys
import tempfile
import threading
import time

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

NAME = "org.kde.StatusNotifierWatcher"
APP = os.path.abspath(sys.argv[1])
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
loop = GLib.MainLoop()
labels, lines, second = [], [], []


class Watcher(dbus.service.Object):
    @dbus.service.method(NAME, in_signature="s", sender_keyword="sender")
    def RegisterStatusNotifierItem(self, service, sender=None):
        path = service if service.startswith("/") else "/StatusNotifierItem"
        GLib.timeout_add(1500, read_menu, sender, path)

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, _iface, prop):
        return {"IsStatusNotifierHostRegistered": True, "ProtocolVersion": 0}.get(
            prop, dbus.Array([], signature="s")
        )

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, _iface):
        return {"IsStatusNotifierHostRegistered": True, "ProtocolVersion": 0}

    @dbus.service.signal(NAME)
    def StatusNotifierHostRegistered(self):
        pass


def read_menu(sender, path):
    item = bus.get_object(sender, path)
    menu = item.Get("org.kde.StatusNotifierItem", "Menu", dbus_interface=dbus.PROPERTIES_IFACE)
    _, (_, _, children) = bus.get_object(sender, menu).GetLayout(
        0, -1, ["label", "enabled", "toggle-state"], dbus_interface="com.canonical.dbusmenu"
    )
    labels[:] = [str(c[1].get("label", "—")) for c in children]
    return False


def watch(p):
    for line in p.stderr:
        line = line.rstrip()
        if line.startswith("vizrs-appmanager"):
            print(line, flush=True)
            lines.append(line)
            # przy pierwszym schowaniu: drugi start z menu systemu
            if line.endswith("okno schowane") and not second:
                time.sleep(0.5)
                r = subprocess.run([APP], env=env, timeout=10, stderr=subprocess.DEVNULL)
                second.append(r.returncode)
    p.wait()
    GLib.idle_add(loop.quit)


watcher = Watcher(bus, "/StatusNotifierWatcher")
owned = dbus.service.BusName(NAME, bus)
with tempfile.TemporaryDirectory() as tmp:
    env = {**os.environ, "VIZRS_CONFIG": tmp, "VIZRS_LANG": "pl"}
    p = subprocess.Popen([APP, "--tray-test"], env=env, stderr=subprocess.PIPE, text=True)
    threading.Thread(target=watch, args=(p,), daemon=True).start()
    GLib.timeout_add_seconds(50, lambda: (p.kill(), loop.quit()))
    loop.run()
    left = os.listdir(tmp)

failures = 0


def ok(cond, msg, info=""):
    global failures
    print(("PASS " if cond else "FAIL ") + msg + ("" if cond else f" → {info}"))
    failures += not cond


short = [x.split(": ", 1)[1].split("–")[-1].strip() for x in lines]
print("menu:", labels)
ok(p.returncode == 0, "„Zakończ” kończy program", p.returncode)
ok(labels[:1] == ["Pokaż okno"] and labels[-1:] == ["Zakończ"], "menu ikony: od „Pokaż okno” do „Zakończ”", labels)
ok(sum("VizRS" in x for x in labels) == 3, "trzy aplikacje pakietu w menu", labels)
ok("Po zamknięciu okna zostań w zasobniku" in labels, "przełącznik zostawania w zasobniku", labels)
ok(short.count("glow") == 2 and short.count("okno pokazane") == 1, "okno wraca z zasobnika", short)
ok(short.count("okno schowane") == 2, "zamknięcie okna zostawia program w zasobniku", short)
ok(second == [0] and "appmanager.show" not in left, "drugi start oddaje okno schowanemu programowi", (second, left))
sys.exit(1 if failures else 0)
