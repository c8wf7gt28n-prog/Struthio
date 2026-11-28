"""Kas 1.1.7 frames: the computer's window with the bar under it, the foot folded and HALT on the bar, as the session shows
them. One look per run: GRAPHITE_APPEARANCE and GRAPHITE_CRT come from the environment. Invented content only."""
import os, sys, tempfile
from pathlib import Path
from unittest.mock import patch
OUT = Path(sys.argv[1]);NAME = sys.argv[2];W, H, BAR = 1920, 1200, 44
RUN = Path(tempfile.mkdtemp(prefix='kas-frame-'))
home = Path(os.environ['HOME'])
for folder, files in (('Documents', ('Letter to the landlord.odt', 'Budget 2026.ods', 'Lease - Flat 3 Orchard Row.pdf')),
                      ('Downloads', ('bank-statement-2026-10.pdf', 'holiday-photos.zip', 'recipe-lentil-soup.txt')),
                      ('Pictures', ()), ('Music', ()), ('Desktop', ())):
    (home / folder).mkdir(parents=True, exist_ok=True)
    for f in files:(home / folder / f).write_text('invented\n' * 40)
os.environ.update(QT_QPA_PLATFORM='offscreen', ARC_LEDGER_EMBEDDED='1', ARC_LEDGER_DISABLE_BOOK_WATCHER='1',
                  ARC1_WORKBENCH_CONFIG_HOME=str(RUN / 'profile'), ARC_LEDGER_CONCERN=str(RUN / 'Concern'))
os.environ.pop('ARC_LEDGER_XSESSION', None)
sys.path.insert(0, str(Path.cwd()));sys.dont_write_bytecode = True
from PySide6.QtCore import QProcess
from PySide6.QtGui import QImage, QPainter, QColor
from PySide6.QtWidgets import QMessageBox
from PySide6.QtTest import QTest
from workbench.qt_app import make_app, WorkbenchWindow
from workbench import locations, clip, foot_fold_qt
from workbench.engineering_kernel import Kernel
from workbench.session import Session
for target, name in ((clip, '_request'), (Kernel, 'launch'), (Kernel, 'submit')):patch.object(target, name, side_effect=AssertionError('held')).start()
patch.object(QMessageBox, 'question', return_value=QMessageBox.Yes).start()
patch.object(foot_fold_qt, 'bar_standing', return_value=True).start()
app = make_app([]);root = locations.office(RUN / 'workspace');session = Session(RUN / 'profile/session.json', root)
w = WorkbenchWindow(root, session, restore=False)
patch.object(QProcess, 'startDetached', side_effect=AssertionError('held')).start()
def settle(ms=25, n=2):
    for _ in range(n):app.processEvents();QTest.qWait(ms)
w.resize(W, H - BAR);w.show();settle(200, 8)
try:print('folded', foot_fold_qt.fold(w))
except Exception as exc:print('fold failed', exc)
from workbench import bar_qt
bar = bar_qt.Bar(w);bar.standing = True;w.graphite_bar = bar;w.system_dock = bar;bar.resize(W, BAR)
try:bar.arrange()
except Exception as exc:print('arrange', exc)
bar.show();settle(100, 6)
ctl = getattr(w, 'kas_bar', None)
if ctl is not None:
    try:print('halt adopted', ctl.adopt_halt())
    except Exception as exc:print('adopt', exc)
settle(100, 6)
from workbench.shell2 import SlateFace
faces = w.findChildren(SlateFace)
if faces and os.environ.get('SAY'):
    faces[0].say(os.environ['SAY']);QTest.qWait(int(os.environ.get('WAIT', '1200')))
settle(100, 4)
image = QImage(W, H, QImage.Format_RGB32);image.fill(QColor('#000000'))
p = QPainter(image);p.drawPixmap(0, 0, w.grab());p.drawPixmap(0, H - BAR, bar.grab());p.end()
image.save(str(OUT / ('%s.png' % NAME)));print('saved', NAME)
