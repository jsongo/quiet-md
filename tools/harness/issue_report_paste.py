"""#1001: simulated HTML clipboard with twelve distinct embedded images and labels."""
import base64
from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

from PIL import Image, ImageDraw

out = Path(os.environ['SHOTS_DIR']).resolve()
out.mkdir(exist_ok=True, parents=True)
out = Path(tempfile.mkdtemp(prefix='report-', dir=out))
print(out, flush=True)
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    lib = root/'notes'
    (lib/'.quiet').mkdir(parents=True)
    (lib/'.quiet/preferences.json').write_text(json.dumps(dict(language='en', appearance='light',
        auto_update=False, quick_hotkey=False, remote_images=False, seen_version='9.9.9')))
    (lib/'Report.xml').write_text('<title>Report</title>\n<p>Start</p>\n')
    (lib/'Other.md').write_text('Other page\n')
    images = []
    preview = bool(os.getenv('REPORT_PREVIEW'))
    parts = ['<article>' if preview else '<article><h2>流程验证报告</h2>']
    for i in range(1, 13):
        photo = Image.new('RGB', (420, 76), (30, 65+10*i, 145))
        draw = ImageDraw.Draw(photo)
        draw.text((18,20), f'Step {i:02}', fill='white', font_size=24)
        draw.rectangle((125,32,125+22*i,44), fill='white')
        buf = BytesIO()
        photo.save(buf, format='PNG')
        images.append(buf.getvalue())
        src = 'data:image/png;base64,'+base64.b64encode(images[-1]).decode()
        if os.getenv('BINARY_REPORT') and i%2 == 0:
            src = 'data:image/png,'+''.join(f'%{b:02X}' for b in images[-1])
        if os.getenv('ENCODED_REPORT'):
            prefix, data = src.split(',', 1)
            src = prefix+','+(data.rstrip('=') if i%2 else '%69%0A'+data[1:].replace('+','%2B').replace('/','%2F').replace('=','%3D'))
        ref = f'src="{src}"' if preview or i%2 else f'src="blob:https://example.org/{i}" data-original="{src}"'
        img = f'<img {ref}>'
        if os.getenv('RESPONSIVE_REPORT') and i%6 == 2:
            img = f'<img src="blob:https://example.org/{i}" srcset="{src} 2x">'
        if os.getenv('RESPONSIVE_REPORT') and i%6 == 4:
            img = f'<picture><source srcset="{src} 2x"><img src="blob:https://example.org/{i}"></picture>'
        if os.getenv('EMPTY_PLACEHOLDERS') and i%2 == 0:
            img = f'<img src="blob:https://example.org/{i}" data-original="data:image/png;base64," srcset="{src} 2x">'
        if (os.getenv('BLANK_ESCAPES') or os.getenv('INVALID_REPORT')) and i%2 == 0:
            empty = 'data:image/png;base64,' + ('...' if os.getenv('INVALID_REPORT') else '%0D%0A%20')
            if i%6 == 2:
                img = f'<img src="{empty}" srcset="{src} 1x">'
            elif i%6 == 4:
                img = f'<img src="blob:x" data-src="{empty}" data-original="{src}">'
            else:
                img = f'<picture><source srcset="{empty} 2x, {src} 1x"><img src="blob:y"></picture>'
        if os.getenv('WRAPPED_REPORT') and i%2 == 0:
            prefix, data = src.split(',', 1)
            data = '&#13;&#10; '.join(data[j:j+76] for j in range(0,len(data),76))
            img = f'<img src="{prefix},{data}">'
        if os.getenv('UPPER_REPORT') and i%2 == 0:
            img = f'<img src="{src.replace("data:image/png;base64", "DATA:IMAGE/PNG;BASE64")}">'
        if os.getenv('LOCAL_REPORT') and i%3 == 0:
            path = root/f'图表 #{i} 50%.png'
            path.write_bytes(images[-1])
            uri = path.as_uri()
            img = f'<img src="{uri}?lastModify=123">'
        if not preview:
            parts.append(f'<p>步骤 {i:02}</p>')
        parts.append(f'<figure>{img}<figcaption>说明 {i:02}</figcaption></figure>')
    if preview:
        (root/'preview.png').write_bytes(images[0])
    page = root/'report.html'
    page.write_text(''.join(parts)+'</article>', encoding='utf-8')
    mod = 'cmd' if sys.platform == 'darwin' else 'ctrl'
    bitmap = f'clip image {root}/preview.png\n' if preview else ''
    script = root/'script'
    script.write_text(f"""resize 1180 780
wait 1500
row Report
wait 750
clicktext Start
key {'cmd-right' if mod == 'cmd' else 'end'}
key enter
wait 500
clip clear
clip html {page}
{bitmap}key {mod}-v
wait 1500
key {mod}-s
wait 800
shot bottom
row Other
wait 450
showing Other
row Report
wait 800
showing Report
key {'cmd-up' if mod == 'cmd' else 'ctrl-home'}
wait 800
shot top
""", encoding='utf-8')
    subprocess.run([sys.executable, '-X', 'utf8', Path(__file__).with_name('run.py'), script, lib, out], check=True,
                   env=dict(os.environ, FDL_LIB_NAME='lib'))
    saved = out/'lib'
    doc = ET.fromstring('<doc>'+(saved/'Report.xml').read_text(encoding='utf-8')+'</doc>')
    text = ''.join(doc.itertext())
    nodes = list(doc.iter('img'))
    expected = list(enumerate(images, 1))
    baseline = os.environ.get('BASELINE') == '1'
    if baseline:
        expected = expected[:1] if preview else expected[::2]
    assert len(nodes) == len(expected), len(nodes)
    for node,(i,image) in zip(nodes, expected):
        if not (preview and baseline):
            assert (preview or f'步骤 {i:02}' in text) and node.get('caption') == f'说明 {i:02}', node.attrib
        rel = node.get('href') or node.get('src')
        assert rel.startswith('Report.assets/'), (i, rel[:50])
        assert (saved/rel).read_bytes() == image, rel
    if not preview and not baseline:
        order = [node.get('caption') if node.tag == 'img' else node.text
                 for node in doc.iter() if node.tag == 'img' or (node.text or '').startswith('步骤 ')]
        assert order == [f'{kind} {i:02}' for i in range(1, 13) for kind in ('步骤', '说明')], order
    print(len(nodes), 'preview only' if preview and baseline else 'images and captions retained')
