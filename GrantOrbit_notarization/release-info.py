#!/usr/bin/env python3
"""Record actual bundle/signature/notarization state, never credentials or user data."""
import datetime,json,pathlib,plistlib,re,subprocess,sys
root=pathlib.Path(sys.argv[1]).resolve();app=root/'GrantOrbit.app'
with (app/'Contents/Info.plist').open('rb') as f: info=plistlib.load(f)
sig=subprocess.run(['codesign','-dv','--verbose=4',str(app)],capture_output=True,text=True)
signature=sig.stdout+sig.stderr
arches=subprocess.check_output(['lipo','-archs',str(app/'Contents/MacOS'/info['CFBundleExecutable'])],text=True).strip().split()
developer_id='Authority=Developer ID Application:' in signature
flags=re.search(r'flags=0x[0-9a-fA-F]+\(([^)]*)\)',signature)
runtime=bool(flags and 'runtime' in [value.strip() for value in flags.group(1).split(',')])
status={'version':info['CFBundleShortVersionString'],'bundleIdentifier':info['CFBundleIdentifier'],'architectures':arches,'configuration':'release','developerIdSigned':developer_id,'hardenedRuntime':runtime,'secureTimestamp':'Timestamp=' in signature,'notarized':False,'generatedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'blockers':[]}
if sys.argv[2]=='notarized':
 result=json.load(open(root/'reports/notary-result.json'))
 if result.get('status')!='Accepted':raise SystemExit('Cannot mark a submission notarized without Apple acceptance.')
 subprocess.run(['xcrun','stapler','validate',str(app)],check=True)
 status.update(notarized=True,submissionId=result['id'])
else:
 if not developer_id:status['blockers'].append('Install a Developer ID Application certificate with its private key, then rebuild with --identity.')
 status['blockers'].append('Configure notarization credentials in Keychain and run notarize.sh; no Apple submission has been made by build-release.sh.')
(root/'build-info.json').write_text(json.dumps({k:v for k,v in status.items() if k not in ['blockers','notarized','submissionId']},indent=2)+'\n')
(root/'notarization-status.json').write_text(json.dumps(status,indent=2)+'\n')
