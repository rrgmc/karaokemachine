"""Drives the two apps of update-test.sh on one Android device, over adb and the words on the screen.

The released app is a build that no test library reaches, so this reads the screen as Android's own
accessibility services do. update-test.sh gives every argument.
"""

import json
import os
import re
import subprocess
import sys
import time
import urllib.request
import xml.etree.ElementTree as xml

APP = "com.rrgmc.karaokemachine.remote"
CODE = "for-one-night"
REFUSED = "Este aplicativo não tem permissão para usar a rede local"


class Phone:
    def __init__(self, adb, serial, log):
        self.adb, self.serial, self.log, self.pictures = adb, serial, log, 0
        self.version = int(self.sh("getprop ro.build.version.sdk"))

    def run(self, *words, check=True):
        done = subprocess.run([self.adb, "-s", self.serial, *words], capture_output=True, timeout=300)
        out = (done.stdout + done.stderr).decode(errors="replace").replace("\r", "")
        if check and done.returncode:
            raise SystemExit(f"adb {' '.join(words)}: {out}")
        return out

    def sh(self, command, check=True):
        return self.run("shell", command, check=check)

    def nodes(self):
        for _ in range(20):
            # A screen that moves cannot be read, and says so in place of a file.
            out = self.sh("f=/data/local/tmp/ui.xml; rm -f $f; uiautomator dump $f >/dev/null 2>&1; cat $f", check=False)
            start = out.find("<?xml")
            if start >= 0:
                try:
                    found = [n.attrib for n in xml.fromstring(out[start:out.rindex(">") + 1].encode()).iter("node")]
                except xml.ParseError:
                    continue
                # A page keeps its real boxes, a few pixels wide, behind the labels that somebody presses.
                return [n for n in found if self.size(n) > 20]
            time.sleep(0.5)
        self.fail("the screen cannot be read")

    def picture(self, name):
        self.pictures += 1
        path = os.path.join(self.log, f"{self.serial}-{self.pictures:02}-{name}")
        with open(path + ".png", "wb") as file:
            file.write(subprocess.run(
                [self.adb, "-s", self.serial, "exec-out", "screencap", "-p"], capture_output=True).stdout)
        with open(path + ".txt", "w") as file:
            for n in self.nodes():
                if n["text"] or n["content-desc"] or n["clickable"] == "true" or n["checkable"] == "true":
                    file.write(" | ".join([
                        n["class"].split(".")[-1], n["text"], n["content-desc"], n["resource-id"].split("/")[-1],
                        "on" if n["checked"] == "true" else "", n["bounds"]]) + "\n")
        return path + ".png"

    def fail(self, what):
        raise SystemExit(f"FAILED: {what}. The screen is {self.picture('failed')}")

    def find(self, what, kind=""):
        for n in self.nodes():
            # A web view is called by the title of its page.
            if n["class"].endswith("WebView"):
                continue
            if n["class"].endswith(kind) and any(re.search(what, n[k]) for k in ("text", "content-desc", "resource-id")):
                return n
        return None

    def wait(self, what, kind="", seconds=40):
        end = time.time() + seconds
        while True:
            node = self.find(what, kind)
            if node:
                return node
            if time.time() > end:
                self.fail(f"no {what!r} within {seconds} seconds")
            time.sleep(0.3)

    def wait_gone(self, what, seconds=40):
        end = time.time() + seconds
        while self.find(what):
            if time.time() > end:
                self.fail(f"{what!r} is still there")
            time.sleep(0.3)

    @staticmethod
    def middle(node):
        left, top, right, bottom = map(int, re.findall(r"-?\d+", node["bounds"]))
        return (left + right) // 2, (top + bottom) // 2

    @staticmethod
    def size(node):
        left, top, right, bottom = map(int, re.findall(r"-?\d+", node["bounds"]))
        return min(right - left, bottom - top)

    def tap(self, what, kind="", seconds=40):
        x, y = self.middle(self.wait(what, kind, seconds))
        self.sh(f"input tap {x} {y}")
        time.sleep(0.8)

    def type_under(self, label, text):
        """Into the first box after a label, because a box in a web view does not say what it is for."""
        nodes = self.nodes()
        for i, node in enumerate(nodes):
            if re.search(label, node["text"]):
                boxes = [n for n in nodes[i:] if n["class"].endswith("EditText")]
                if boxes:
                    self.sh("input tap %d %d" % self.middle(boxes[0]))
                    time.sleep(0.8)
                    return self.type_in(text)
        self.fail(f"no box under {label!r}")

    def type_in(self, text):
        self.sh("input text '" + text.replace(" ", "%s") + "'")
        # The keyboard covers what comes next.
        if "mInputShown=true" in self.sh("dumpsys input_method | grep mInputShown", check=False):
            self.sh("input keyevent KEYCODE_BACK")
        time.sleep(0.8)

    def scroll_to(self, what, kind=""):
        """Until a whole row of it is on the screen, over the tabs: from here down, and then from the top."""
        height = int(re.search(r"x(\d+)", self.sh("wm size")).group(1))
        for turn in range(24):
            node = self.find(what, kind)
            if node and self.middle(node)[1] < height * 0.85:
                return node
            if turn == 11:
                for _ in range(5):
                    self.sh(f"input swipe 300 {int(height * 0.3)} 300 {int(height * 0.8)} 150")
            else:
                self.sh(f"input swipe 300 {int(height * 0.7)} 300 {int(height * 0.4)} 400")
            time.sleep(0.5)
        self.fail(f"no {what!r} on the whole page")

    def front(self):
        out = self.sh("dumpsys activity activities | grep -m1 -E 'topResumedActivity|mResumedActivity'", check=False)
        return APP in out

    def launch(self):
        # A device that has just started refuses it for a while.
        for _ in range(10):
            self.sh("am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 "
                    f"-n {APP}/.MainActivity >/dev/null 2>&1", check=False)
            time.sleep(2)
            if self.front() or self.find("permission_allow_button$"):
                return
        self.fail("the app does not start")

    def stop(self):
        # As somebody leaves it: to the home screen first, because what it has to write comes then.
        self.home()
        time.sleep(1.5)
        self.sh(f"am force-stop {APP}")

    def home(self):
        self.sh("input keyevent KEYCODE_HOME")
        time.sleep(1)

    def permission(self, allow):
        if self.version < 37:
            return
        self.tap("permission_allow_button$" if allow else "permission_deny_button$")

    def network(self, on):
        word = "disable" if on else "enable"
        self.sh(f"cmd connectivity airplane-mode {word}")


class Machine:
    """The karaoke machine of the test, asked as its owner does."""

    def __init__(self, place):
        self.place = place
        owner = self.call("POST", "/admin/login", {"password": "test-owner"})["token"]
        self.call("PUT", "/admin/access/host-code", {"code": CODE}, owner)
        # One song for each singer, so a phone has singers and not just a name.
        rules = self.call("GET", "/singers/rules")
        rules["queue_order"] = "turns"
        self.call("PUT", "/admin/singers/rules", rules, owner)

    def call(self, method, path, body=None, token=None):
        request = urllib.request.Request(
            f"http://{self.place}/api/v1{path}", method=method,
            headers={"Content-Type": "application/json", **({"Authorization": f"Bearer {token}"} if token else {})},
            data=None if body is None else json.dumps(body).encode())
        answer = urllib.request.urlopen(request, timeout=10).read()
        return json.loads(answer) if answer[:1] in (b"{", b"[") else {}


def step(what):
    print(f"  {what}", flush=True)


def install(phone, apk):
    out = phone.run("install", "-r", apk)
    if "Success" not in out:
        phone.fail(f"{apk} was not installed: {out}")


def use_the_released_app(phone, place):
    """What somebody has after some evenings with it. Returns when it is all on its pages."""
    phone.launch()
    phone.tap(".*", "EditText")
    phone.type_in(f"10.0.2.2:{place.rsplit(':')[-1]}")
    phone.tap("^Save and try again$")
    # Its page does not change by itself when the copy of the songs arrives.
    phone.wait("^Setup$")
    for _ in range(20):
        if phone.find("Song 1001"):
            break
        phone.tap("^Songs$")
    phone.wait("Song 1001")

    for folder in ("Duets", "Slow songs"):
        # The first star that is still empty: of song 1001, and then of song 1002.
        phone.tap("^Add to favorites$")
        phone.wait("^Add to more folders")
        phone.type_under("^Favorites \\d", folder)
        phone.tap("^Add$")
        phone.wait_gone("^Add to more folders")
        # The keyboard scrolled the list under the bar at its top.
        phone.tap("^Songs$")

    # What follows is in the cookies of its web view.
    phone.tap("^Setup$")
    phone.picture("released-setup")
    phone.type_under("^Singing as$", "Ana")
    phone.tap("^Save$")
    phone.wait("^Ana$")
    phone.tap("^Songs$")
    phone.tap("^Add to queue")
    time.sleep(2)
    phone.tap("^Setup$")
    phone.tap("Add another singer on this phone")
    phone.type_under("Add another singer on this phone", "Beto")
    phone.tap("^Add$")
    phone.wait("Who is singing")
    phone.tap("^Enter a code$")
    phone.type_under("^This phone can", CODE)
    phone.tap("^Use$")
    phone.wait("^Host$")
    phone.tap("^Songs$")
    phone.tap("Show more controls")
    phone.tap("^Setup$")
    phone.scroll_to("^locale$")
    phone.tap("^locale$")
    phone.tap("Português \\(Brasil\\)")
    phone.wait("^Configuração$")
    phone.picture("released-at-the-end")


def show_songs(phone, words="Músicas"):
    """The whole list: the app opens at the place where it was left, such as the favorites."""
    phone.tap(f"^{words}$", seconds=60)
    if not phone.find("Song 1001"):
        phone.tap(f"^{words}$")
    phone.wait("Song 1001")


def nothing_is_lost(phone, connected, place):
    """Every thing that `use_the_released_app` left, on the screens of the new app."""
    show_songs(phone)
    if phone.find("ainda não tem músicas|Endereço da máquina"):
        phone.fail("the new app starts as on a new phone")
    # The app draws the switch only while a machine answers.
    if connected and phone.wait("Mostrar mais controles")["checked"] != "true":
        phone.fail("the switch for more controls is off")
    phone.picture("songs")
    phone.tap("^Favoritas$")
    phone.wait("Duets")
    phone.wait("Slow songs")
    phone.tap("Duets")
    phone.wait("Song 1001")
    phone.picture("folder")
    phone.sh("input keyevent KEYCODE_BACK")
    phone.tap("^Configuração$")
    phone.picture("setup")
    phone.scroll_to(f"10\\.0\\.2\\.2:{place.rsplit(':')[-1]}")
    phone.scroll_to("^(Ana|Beto)$")
    if connected:
        # The second singer was the last one to sing, and the first one is in the menu.
        phone.scroll_to("Quem está cantando")
        phone.tap("Quem está cantando")
        phone.tap("^Ana$")
        phone.scroll_to("Esquecer o código")
        phone.wait("^Anfitrião$")
    phone.scroll_to("Português")
    phone.tap("^Músicas$")


def icon(phone):
    """The app's own icon on the home screen. The launcher also offers apps that it expects somebody to open,
    under another description, and those come and go."""
    for node in phone.nodes():
        if node["content-desc"] == "KM Remote":
            return node
    return None


def put_on_the_home_screen(phone):
    """Drags the icon out of the launcher's list, as somebody did once."""
    height = int(re.search(r"x(\d+)", phone.sh("wm size")).group(1))
    for _ in range(4):
        phone.home()
        time.sleep(1)
        if icon(phone):
            return phone.picture("home-before")
        phone.sh(f"input swipe 500 {int(height * 0.8)} 500 {int(height * 0.2)} 300")
        time.sleep(1.5)
        for _ in range(6):
            node = phone.find("^KM Remote$")
            if node:
                break
            phone.sh(f"input swipe 500 {int(height * 0.7)} 500 {int(height * 0.3)} 300")
            time.sleep(1)
        else:
            phone.fail("the launcher does not list KM Remote")
        x, y = phone.middle(node)
        phone.sh(f"input draganddrop {x} {y} 540 {int(height * 0.45)} 2500")
        time.sleep(1.5)
    phone.fail("the icon does not stay on the home screen")


def an_update_with_everything(phone, old, new, place):
    step("using the released app")
    install(phone, old)
    use_the_released_app(phone, place)
    put_on_the_home_screen(phone)

    step("updating while it is on the screen, and starting from the icon on the home screen")
    before = icon(phone)
    phone.sh("input tap %d %d" % phone.middle(before))
    phone.wait("Song 1001|Configuração")
    if not phone.front():
        phone.fail("the released app is not on the screen")
    phone.network(on=False)
    install(phone, new)
    phone.home()
    time.sleep(3)
    phone.picture("home-after")
    after = icon(phone)
    if not after or after["bounds"] != before["bounds"]:
        phone.fail("the icon is not where it was on the home screen")
    phone.sh("input tap %d %d" % phone.middle(after))

    step("the first start, without a network and with the permission refused")
    phone.permission(allow=False)
    nothing_is_lost(phone, False, place)
    if phone.version >= 37:
        phone.tap("^Configuração$")
        phone.scroll_to(REFUSED)
        phone.picture("refused")

    step("the next start, with the permission and without a network, which then comes back")
    phone.stop()
    phone.launch()
    phone.permission(allow=True)
    show_songs(phone)
    if phone.find(REFUSED):
        phone.fail("the app says that it has no permission")
    phone.network(on=True)
    phone.tap("^Configuração$")
    phone.scroll_to("Quem está cantando")
    nothing_is_lost(phone, True, place)

    step("another start, which takes nothing over again")
    show_songs(phone)
    phone.tap("Mostrar mais controles")
    phone.tap("^Configuração$")
    phone.scroll_to("Português")
    phone.tap("Português")
    phone.tap("^English")
    phone.wait("^Setup$")
    phone.stop()
    phone.launch()
    show_songs(phone, "Songs")
    if phone.wait("Show more controls")["checked"] == "true":
        phone.fail("the switch is on again")
    phone.tap("^Favorites$")
    phone.wait("Duets")
    phone.picture("another-start")


def an_update_of_an_unopened_app(phone, old, new):
    step("updating a released app that was never opened")
    phone.network(on=True)
    phone.run("uninstall", APP)
    install(phone, old)
    install(phone, new)
    phone.launch()
    phone.permission(allow=True)
    phone.wait("Machine address", seconds=60)
    phone.picture("never-opened")


def main():
    adb, serial, log, place, old, new = sys.argv[1:]
    phone = Phone(adb, serial, log)
    if f"package:{APP}" in phone.sh("pm list packages").split():
        raise SystemExit(f"{APP} is installed on this device: remove it first")
    Machine(place)
    try:
        an_update_with_everything(phone, old, new, place)
        an_update_of_an_unopened_app(phone, old, new)
    finally:
        phone.network(on=True)
        phone.run("uninstall", APP, check=False)
        phone.home()


main()
