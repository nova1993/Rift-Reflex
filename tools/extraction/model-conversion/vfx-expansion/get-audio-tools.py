import sys,zipfile,io,concurrent.futures
from pathlib import Path
R=Path(__file__).resolve().parent.parent;sys.path.insert(0,str(R/'pydeps'));import requests
O=R/'vfx-expansion/tools';O.mkdir(parents=True,exist_ok=True)
r=requests.get('https://api.github.com/repos/vgmstream/vgmstream/releases/latest',timeout=40);r.raise_for_status();o=r.json();assets=[a for a in o['assets'] if 'win' in a['name'].lower() and a['name'].endswith('.zip')];print([(a['name'],a['size']) for a in assets]);a=next(x for x in assets if '64' in x['name'])
def fetch(url,dest):
 resp=requests.get(url,timeout=90);resp.raise_for_status();z=zipfile.ZipFile(io.BytesIO(resp.content));z.extractall(dest);return str(dest)
with concurrent.futures.ThreadPoolExecutor() as ex:
 fs=[ex.submit(fetch,a['browser_download_url'],O/'vgmstream'),ex.submit(fetch,'https://codeload.github.com/bnnm/wwiser/zip/refs/heads/master',O/'wwiser')]
 for f in fs:print(f.result())
