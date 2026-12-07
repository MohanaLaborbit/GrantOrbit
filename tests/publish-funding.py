"""Exercise the actual publish script against a disposable local remote; no network."""
from pathlib import Path
import os, subprocess, tempfile
script=Path(__file__).resolve().parents[1]/'scripts/publish-funding.sh'
with tempfile.TemporaryDirectory(prefix='grantorbit-publish-') as tmp:
    root=Path(tmp); remote=root/'remote.git'; checkout=root/'checkout'
    def run(*args, cwd=None, env=None):
        return subprocess.check_output(args,cwd=cwd,env=env,stderr=subprocess.STDOUT,text=True).strip()
    run('git','init','--bare',str(remote));run('git','clone',str(remote),str(checkout))
    run('git','config','user.name','Fixture',cwd=checkout);run('git','config','user.email','fixture@example.org',cwd=checkout)
    (checkout/'private-workspace-fixture.txt').write_text('must never enter the catalogue branch')
    run('git','add','.',cwd=checkout);run('git','commit','-m','Application fixture',cwd=checkout);run('git','push','origin','HEAD:main',cwd=checkout)
    original=run('git','rev-parse','HEAD',cwd=checkout)
    prior=None
    for n in range(2):
        (checkout/'funding.db').write_text(f'public fixture {n}')
        (checkout/'catalogue.json').write_text('{"public":'+str(n)+'}')
        env=dict(os.environ,RUNNER_TEMP=str(root/f'runner-{n}'));Path(env['RUNNER_TEMP']).mkdir()
        run('bash',str(script),cwd=checkout,env=env)
        head=run('git','--git-dir',str(remote),'rev-parse','funding-data')
        names=run('git','--git-dir',str(remote),'ls-tree','--name-only',head).splitlines()
        assert names==['catalogue.json','funding.db'],names
        assert run('git','rev-parse','HEAD',cwd=checkout)==original
        assert run('git','--git-dir',str(remote),'rev-parse','main')==original
        if prior:assert run('git','--git-dir',str(remote),'rev-parse',f'{head}^')==prior
        prior=head
    print('Publication integration passed: public-only branch, fast-forward refresh, application branch preserved.')
