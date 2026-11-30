import { useEffect, useState } from 'react';

type Platform = 'mac-arm' | 'mac' | 'other' | null;

type Props = {
  releaseUrl: string;
  repoUrl: string;
};

export default function DownloadPanel({ releaseUrl, repoUrl }: Props) {
  const [platform, setPlatform] = useState<Platform>(null);

  useEffect(() => {
    if (!/Macintosh|Mac OS X/i.test(navigator.userAgent)) {
      setPlatform('other');
      return;
    }

    let renderer = '';
    try {
      const gl = document.createElement('canvas').getContext('webgl');
      const ext = gl?.getExtension('WEBGL_debug_renderer_info');
      if (gl && ext) renderer = String(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL));
    } catch {
      renderer = '';
    }

    setPlatform(/Apple M\d|Apple GPU/i.test(renderer) ? 'mac-arm' : 'mac');
  }, []);

  let note = '不确定芯片型号时，在  关于本机 里可以看，再按对应构建下载。';
  if (platform === 'mac-arm') note = '看起来你用的是 Apple Silicon Mac，下载对应构建即可。';
  if (platform === 'mac') note = '已确认是 macOS，芯片型号可在  关于本机 查看。';
  if (platform === 'other') note = '目前只提供 macOS 版本；下载页里也能直接看源码。';

  return (
    <div>
      <div className="download-actions">
        <a className="btn btn-primary" href={releaseUrl} target="_blank" rel="noopener noreferrer">
          去 Releases 下载
        </a>
        <a className="btn btn-quiet" href={repoUrl} target="_blank" rel="noopener noreferrer">
          查看源码
        </a>
      </div>

      <p className="arch-note">{note}</p>

      <details className="first-run">
        <summary>第一次打不开？</summary>
        <p>
          应用是自签名、未经 Apple 公证。第一次打开请右键图标选「打开」；或在终端执行{' '}
          <code>xattr -cr "/Applications/DNA位点查询.app"</code>（换成你实际放的位置）后重开。
          导入原始数据时 macOS 会询问一次文件访问权限，允许即可。
        </p>
      </details>
    </div>
  );
}
