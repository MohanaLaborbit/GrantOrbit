"""Submission must stop before contacting Apple for non-distribution signatures."""
import json,os,pathlib,plistlib,shutil,subprocess,tempfile,unittest
ROOT=pathlib.Path(__file__).resolve().parents[1]
class SubmissionPreflight(unittest.TestCase):
 def test_runtime_metadata_accepts_combined_signature_flags(self):
  for flags,expected in [('runtime',True),('adhoc,runtime',True),('adhoc',False)]:
   with self.subTest(flags=flags),tempfile.TemporaryDirectory(prefix='grantorbit-signature-test-') as name:
    root=pathlib.Path(name);contents=root/'GrantOrbit.app/Contents';contents.mkdir(parents=True)
    with (contents/'Info.plist').open('wb') as f:plistlib.dump({'CFBundleShortVersionString':'0.7.0','CFBundleIdentifier':'com.grantorbit.test','CFBundleExecutable':'test'},f)
    binpath=root/'bin';binpath.mkdir()
    for tool,body in [('codesign','printf "%s\\n" "$QA_SIGNATURE" >&2'),('lipo','echo arm64')]:
     file=binpath/tool;file.write_text('#!/bin/bash\n'+body+'\n');file.chmod(0o755)
    env={**os.environ,'PATH':str(binpath)+os.pathsep+os.environ['PATH'],'QA_SIGNATURE':f'Signature=adhoc\nflags=0x10002({flags})'}
    subprocess.run(['python3',str(ROOT/'GrantOrbit_notarization/release-info.py'),str(root),'built'],env=env,check=True)
    status=json.loads((root/'notarization-status.json').read_text())
    self.assertEqual(status['hardenedRuntime'],expected);self.assertFalse(status['developerIdSigned']);self.assertFalse(status['notarized'])
 def test_inappropriate_signatures_never_invoke_notarytool(self):
  for authority in ['Signature=adhoc','Authority=Apple Development: Test User (TESTTEAM)']:
   with self.subTest(authority=authority),tempfile.TemporaryDirectory(prefix='grantorbit-notary-test-') as name:
    root=pathlib.Path(name);(root/'GrantOrbit.app').mkdir();binpath=root/'bin';binpath.mkdir()
    shutil.copyfile(ROOT/'GrantOrbit_notarization/notarize.sh',root/'notarize.sh')
    tool=binpath/'codesign';tool.write_text('#!/bin/bash\nif [[ "$1" == "-dv" ]]; then printf "%s\\n" "$QA_SIGNATURE" "flags=0x10000(runtime)" "Timestamp=test" >&2; fi\nexit 0\n');tool.chmod(0o755)
    tool=binpath/'xcrun';tool.write_text('#!/bin/bash\ntouch "$QA_NETWORK_MARKER"\nexit 99\n');tool.chmod(0o755)
    marker=root/'unexpected-upload';env={**os.environ,'PATH':str(binpath)+os.pathsep+os.environ['PATH'],'QA_SIGNATURE':authority,'QA_NETWORK_MARKER':str(marker)}
    result=subprocess.run(['bash',str(root/'notarize.sh')],env=env,capture_output=True,text=True)
    self.assertEqual(result.returncode,2,result.stdout+result.stderr);self.assertIn('NOT SUBMITTED',result.stderr);self.assertFalse(marker.exists());self.assertFalse((root/'reports/notary-result.json').exists())
if __name__=='__main__':unittest.main()
