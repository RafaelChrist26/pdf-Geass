"""Native accessibility-tree and real key sample on a fresh private Xvfb + D-Bus.
No PDF input or real user profile. Not a WCAG conformance assessment.
"""
import atexit,os,subprocess,sys,tempfile,time
from pathlib import Path
if not os.getenv('IG_PRIVATE_A11Y_DISPLAY'):
    with tempfile.TemporaryDirectory() as runtime:
        env=dict(os.environ,IG_PRIVATE_A11Y_DISPLAY='1',GDK_BACKEND='x11',GTK_A11Y='atspi',XDG_RUNTIME_DIR=runtime)
        env.pop('NO_AT_BRIDGE',None)
        raise SystemExit(subprocess.run(['dbus-run-session','--','xvfb-run','-a','-s','-screen 0 1280x900x24',sys.executable,__file__,*sys.argv[1:]],env=env).returncode)
import gi
gi.require_version('Atspi','2.0');from gi.repository import Atspi
# Under Xvfb there need not be a systemd user service manager.
registry=next(p for p in map(Path,['/usr/lib/at-spi2-registryd','/usr/libexec/at-spi2-registryd','/usr/lib/at-spi2-core/at-spi2-registryd']) if p.is_file())
service=subprocess.Popen([registry],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
atexit.register(lambda: service.terminate() if service.poll() is None else None)
for prop in ['IsEnabled','ScreenReaderEnabled']:
    subprocess.run(['gdbus','call','--session','--dest','org.a11y.Bus','--object-path','/org/a11y/bus','--method','org.freedesktop.DBus.Properties.Set','org.a11y.Status',prop,'<true>'],check=True,stdout=subprocess.DEVNULL)
Atspi.init()
def until(f,label):
    end=time.monotonic()+14
    while time.monotonic()<end:
        v=f()
        if v:return v
        time.sleep(.15)
    raise RuntimeError(label)
def tree(el,limit=1200):
    todo=[el];i=0
    while todo:
        v=todo.pop();i+=1
        if i>limit:raise ValueError('Unexpected accessibility tree size')
        yield v
        todo.extend(v.get_child_at_index(n) for n in range(v.get_child_count()) if v.get_child_at_index(n))
def key(*keys):subprocess.run(['xdotool','key','--clearmodifiers',*keys],check=True)
with tempfile.TemporaryDirectory() as tmp:
    env=dict(os.environ,XDG_DATA_HOME=tmp+'/data',XDG_CACHE_HOME=tmp+'/cache',XDG_CONFIG_HOME=tmp+'/config')
    app=subprocess.Popen([Path(sys.argv[1]).resolve()],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    try:
        def window():return subprocess.run(['xdotool','search','--onlyvisible','--name','^Immergreen PDF$'],capture_output=True,text=True).stdout.strip().splitlines()
        wid=until(window,'No GUI window')[0];subprocess.run(['xdotool','windowfocus',wid],check=True)
        def root():
            d=Atspi.get_desktop(0)
            for i in range(d.get_child_count()):
                a=d.get_child_at_index(i)
                if a and a.get_process_id()==app.pid:return a
        a=until(root,'App missing from AT-SPI')
        def find(name,role=None,focused=False):
            return next((v for v in tree(a) if v.get_name()==name and (not role or v.get_role_name()==role) and (not focused or v.get_state_set().contains(Atspi.StateType.FOCUSED))),None)
        until(lambda:any(v.get_name().strip()=='Open' and v.get_role()==Atspi.Role.PUSH_BUTTON for v in tree(a)),'Open button has no accessible name/role')
        key('ctrl+shift+p');until(lambda:find('Commands','dialog'),'Command dialog not exposed')
        until(lambda:find('Filter commands',focused=True),'No accessible focus in palette')
        key('Tab');until(lambda:any(v.get_state_set().contains(Atspi.StateType.FOCUSED) and v.get_role()==Atspi.Role.PUSH_BUTTON for v in tree(a)),'Tab did not reach action')
        key('Escape');until(lambda:not find('Commands','dialog'),'Escape did not dismiss modal');key('ctrl+shift+p');until(lambda:find('Filter commands',focused=True),'Cannot re-enter palette')
        print('NATIVE_A11Y: Open name/role; Ctrl+Shift+P dialog, focused filter, Tab action, Escape and re-entry passed on the private Linux display.')
    except RuntimeError:
        if 'a' in locals():print('AT-SPI roles in isolated empty app:',sorted(set(v.get_role_name() for v in tree(a))))
        raise
    finally:
        app.terminate();app.wait(timeout=10)
        if service.poll() is None:service.terminate();service.wait(timeout=5)
