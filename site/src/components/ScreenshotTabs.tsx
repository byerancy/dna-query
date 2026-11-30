import { useState } from 'react';

const shots = [
  {
    id: 'query',
    label: '查询',
    src: '/screenshots/query.png',
    caption: '首页：拖入原始数据文件，再粘贴任何含 rs 号的文本。',
    alt: '应用首页，显示数据导入区与粘贴查询输入框',
  },
  {
    id: 'result',
    label: '结果',
    src: '/screenshots/result.png',
    caption: '结果页：位点按命中、不一致、缺失、未检测四类分别列出。',
    alt: '查询结果页，按四类展示位点基因型与声明文本',
  },
  {
    id: 'prompt',
    label: '提示词',
    src: '/screenshots/prompt.png',
    caption: '提示词页：一段可以直接复制给大模型的初始指令。',
    alt: '提示词页，展示可复制的初始指令正文',
  },
];

export default function ScreenshotTabs() {
  const [active, setActive] = useState(0);
  const shot = shots[active];

  return (
    <div className="shots">
      <div className="shots-tabs" role="tablist" aria-label="界面截图">
        {shots.map((item, i) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            id={`tab-${item.id}`}
            aria-controls="shot-panel"
            aria-selected={active === i}
            onClick={() => setActive(i)}
          >
            {item.label}
          </button>
        ))}
      </div>

      <div className="window" id="shot-panel" role="tabpanel" aria-labelledby={`tab-${shot.id}`}>
        <div className="window-bar">
          <span className="window-dot" />
          <span className="window-dot" />
          <span className="window-dot" />
          <span className="window-title">DNA 位点查询</span>
        </div>
        <img src={shot.src} alt={shot.alt} loading="lazy" />
      </div>

      <p className="shots-caption">{shot.caption}</p>
    </div>
  );
}
