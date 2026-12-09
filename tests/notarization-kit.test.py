"""Submission must stop before contacting Apple for non-distribution signatures."""
import os,pathlib,shutil,subprocess,tempfile,unittest
ROOT=pathlib.Path(__file__).resolve().parents[1]
class SubmissionPreflight(unittest.TestCase):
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
