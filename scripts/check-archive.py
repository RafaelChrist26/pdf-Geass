"""Runner-local validation; no jar or PDF is included in app resources or uploaded."""
import hashlib,os,subprocess,sys,urllib.request
from pathlib import Path
root=Path(__file__).resolve().parents[1];cache=root/'.cache/archive-audit';cache.mkdir(parents=True,exist_ok=True)
pins={'fontbox':'7a09fcb0c630e471ac26b347ca45a0d8aef5a969cc59aebff1c57fe92293e2b1','logging':'6d7a744e4027649fbb50895df9497d109f98c766a637062fe8d2eabbb3140ba4','pdfbox-io':'191eac63756ff0dbc841e397e97cfa0cbdfd2515972d60ef5639a0aa884a7e47','pdfbox':'87b9122b78f521fef83e2806d98e7e483e049f087ea6267b72d319f672019101','preflight':'40785f70166b9a7a78057990b8634cb1513f6871ade5853e4c22a62e2f4800e3','xmpbox':'013441653c602814eee41a3cd8305e06508740de7fbbf751c5347fa3c4d227f8'}
cp=[]
for name,sha in pins.items():
    path=cache/(name+'.jar')
    url=('commons-logging/commons-logging/1.3.5/commons-logging-1.3.5.jar' if name=='logging' else f'org/apache/pdfbox/{name}/3.0.6/{name}-3.0.6.jar')
    if not path.exists():
        try: urllib.request.urlretrieve('https://repo.maven.apache.org/maven2/'+url,path)
        except urllib.error.HTTPError as error:
            if error.code!=429:raise
            urllib.request.urlretrieve('https://maven-central.storage-download.googleapis.com/maven2/'+url,path)
    if hashlib.sha256(path.read_bytes()).hexdigest()!=sha:raise ValueError('Validator checksum: '+name)
    cp.append(str(path))
# Windows runners may have Java 8 first on PATH. Source launch needs JDK 11+.
java=Path(os.environ['JAVA_HOME_17_X64'])/'bin/java.exe' if os.name=='nt' and 'JAVA_HOME_17_X64' in os.environ else 'java'
subprocess.run([java,'--class-path',os.pathsep.join(cp),root/'tests/m5/ArchiveCheck.java',sys.argv[1]],check=True)
