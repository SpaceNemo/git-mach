(() => {
  'use strict';

  const I18N = {
    zh: {
      pageTitle: 'GitMach — 为大仓库与高密度工作流打造的高性能 Git 桌面客户端',
      nav: {
        playground: '交互体验',
        features: '核心能力',
        themes: '主题引擎',
        arch: '架构与命令',
      },
      hero: {
        badge: 'v1.0.0 · Tauri 2.0 + Rust · GPL-3.0 开源',
        title: '为大仓库与高密度 Git 工作流打造的<span class="accent-word">音速引擎</span>',
        subtitle:
          '以 Rust 与 libgit2 驱动核心状态读取，配合 Vue 3 虚拟滚动与 Web Worker 异步 Diff 解析。即使面对数十万提交与海量变更文件，也能以毫秒级响应完成浏览、拣选、变基与冲突裁决。',
        ctaDownload: '前往 GitHub Releases 下载',
        ctaExplore: '探索核心能力',
        m1: 'mmap 内存映射分块',
        m2: '历史滑动分页窗口',
        m3: '内置深浅色主题',
        m4: '轻量安装包体积',
      },
      wb: {
        tabGraph: '提交图谱',
        tabDiff: '双栏 Diff',
        tabCherry: '批量 Cherry-pick',
        searchPlaceholder: '筛选分支...',
        localBranches: '本地分支 (4)',
        remoteBranches: '远程分支 (3)',
        noMatch: '无匹配分支',
        diffSplit: '双栏对比',
        diffUnified: '统一视图',
        diffOldHead: '修改前 (HEAD)',
        diffNewHead: '工作区修改',
        diffUnifiedHead: '统一补丁视图',
        cpHeader: '祖先拓扑排序 · patch-id 去重预校验',
        cpRun: '运行预检演示',
        cpRunning: '预检执行中...',
        cpIdle: '待执行：已按提交祖先深度完成拓扑排序（3 条虚构示例提交）。',
        cpStepLog: [
          '正在计算祖先拓扑顺序并校验跨提交依赖关系...',
          '正在比对 patch-id 指纹以跳过上游已合入的等效变更...',
          '队列预检完成：3 条提交可安全依次应用至目标分支。',
        ],
        cpPending: '待校验',
        cpChecking: '校验中',
        cpDone: '已通过',
        statusDemo: '演示仓库 (虚构数据)',
      },
      feat: {
        kicker: 'ENGINE CAPABILITIES',
        title: '针对高频开发痛点重构每一条交互链路',
        subtitle: '不堆砌冗余视觉噱头，聚焦大仓库性能瓶颈、复杂历史整理与零失误提交体验。',
        c1Title: '大文件安全拦截与 64 KB 内存映射预览',
        c1Desc:
          '自动识别超过阈值的大型文本与二进制资产，避免主线程卡死；借助 memmap2 按 64 KB 滑窗按需读取，支持任意字节偏移翻页与二进制逻辑锁防覆盖。',
        c2Title: '批量 Cherry-pick 拓扑编排',
        c2Desc:
          '支持 Ctrl / Shift / 框选多条提交后自动拓扑排序、检测遗漏依赖与 patch-id 重复提交；冲突时暂停等待解决，随时恢复或一键整批回滚。',
        c2Step1: '依赖完整',
        c2Step2: '无重复补丁',
        c2Step3: '支持断点恢复',
        c3Title: '交互式 Rebase 与三向冲突解决',
        c3Desc:
          '点击下方动作徽章切换 pick / reword / squash / drop 策略，结合三向合并工作台按 Ours / Theirs 快速裁决或标记冲突状态。',
        c4Title: '高效率工作区：多选暂存、Hunk 级控制与明确报错反馈',
        c4Desc:
          '支持 Ctrl+单击 多选与 Ctrl+A 全选文件批量暂存或解决冲突；单输入框简洁提交配合实时进度条与「绕过提交钩子」开关，完整呈现可复制的 Git 错误弹窗。',
        c4Opt1: '多选快捷操作',
        c4Opt2: '绕过提交钩子',
        c4Opt3: '冲突快速裁决',
      },
      theme: {
        kicker: 'THEME ENGINE',
        title: '6 套原研深浅色主题，支持跟随系统切换',
        subtitle: '点击任意主题色卡，上方的演示工作台将即时同步配色方案。',
        darkLabel: '深色',
        lightLabel: '浅色',
      },
      arch: {
        kicker: 'ARCHITECTURE & CLI',
        title: '轻量化三层架构与本地构建命令',
        subtitle: '前端专注响应与渲染调度，底层交由 Rust 原生进程与内存映射安全处理。',
        diagramLabel: 'SYSTEM TOPOLOGY',
        t1Name: 'UI 渲染层',
        t2Name: 'IPC 桥接层',
        t3Name: 'Rust 原生引擎',
        cmd1: '克隆仓库并安装依赖',
        cmd2: '启动 Tauri 桌面热更新调试',
        cmd3: '构建生产版与简体中文安装包',
      },
      footer: {
        license: '基于 GNU General Public License v3.0 (GPL-3.0) 协议开源',
        releases: '下载发行版',
      },
      common: {
        copy: '复制',
        copiedToast: '已复制到剪贴板',
        emailCopied: '联系邮箱已复制：caoluluu@163.com',
        changedFiles: '变更文件',
      },
    },
    en: {
      pageTitle: 'GitMach — High-Performance Git Desktop Client for Large Repositories',
      nav: {
        playground: 'Playground',
        features: 'Capabilities',
        themes: 'Themes',
        arch: 'Architecture',
      },
      hero: {
        badge: 'v1.0.0 · Tauri 2.0 + Rust · GPL-3.0 Open Source',
        title: 'A Mach-Speed Engine for <span class="accent-word">Large Git Repositories</span>',
        subtitle:
          'Powered by Rust and libgit2 on the native side, paired with Vue 3 virtual scrolling and Web Worker Diff parsing. Navigate hundreds of thousands of commits, cherry-pick queues, and merge conflicts without UI stalls.',
        ctaDownload: 'Download on GitHub Releases',
        ctaExplore: 'Explore Capabilities',
        m1: 'mmap Slice Window',
        m2: 'Sliding History Page',
        m3: 'Built-in Themes',
        m4: 'Installer Footprint',
      },
      wb: {
        tabGraph: 'Commit Graph',
        tabDiff: 'Split Diff',
        tabCherry: 'Batch Cherry-pick',
        searchPlaceholder: 'Filter branches...',
        localBranches: 'Local Branches (4)',
        remoteBranches: 'Remote Branches (3)',
        noMatch: 'No matching branches',
        diffSplit: 'Split View',
        diffUnified: 'Unified View',
        diffOldHead: 'Before (HEAD)',
        diffNewHead: 'Working Tree',
        diffUnifiedHead: 'Unified Patch',
        cpHeader: 'Topological Sort · patch-id Pre-flight',
        cpRun: 'Run Pre-flight Demo',
        cpRunning: 'Running...',
        cpIdle: 'Ready: 3 fictional commits sorted ancestor-first for batch apply.',
        cpStepLog: [
          'Computing ancestor-first topological order and checking commit gaps...',
          'Evaluating patch-id digests to skip upstream-equivalent commits...',
          'Pre-flight complete: all 3 commits are ready for sequential application.',
        ],
        cpPending: 'Pending',
        cpChecking: 'Checking',
        cpDone: 'Verified',
        statusDemo: 'Demo Repo (Fictional Data)',
      },
      feat: {
        kicker: 'ENGINE CAPABILITIES',
        title: 'Engineered for Real-World Scale and Zero-Friction Git Ops',
        subtitle:
          'Built around repository performance bottlenecks, multi-commit reorganization, and clear failure diagnostics.',
        c1Title: 'Large-File Guard & 64 KB Memory-Mapped Preview',
        c1Desc:
          'Intercepts oversized files and binary blobs before they freeze your editor. Streams 64 KB windows on demand via memmap2 with byte-offset scrubbing and logical binary edit locks.',
        c2Title: 'Topological Batch Cherry-Pick Pipeline',
        c2Desc:
          'Select non-contiguous commits via Ctrl, Shift, or marquee drag. GitMach enforces ancestor-first ordering, detects gaps, checks patch-ids, and supports pause/resume or one-click rollback.',
        c2Step1: 'Deps Validated',
        c2Step2: 'No Duplicate Patch',
        c2Step3: 'Atomic Rollback',
        c3Title: 'Interactive Rebase & Three-Way Conflict Desk',
        c3Desc:
          'Click action badges below to cycle pick / reword / squash / drop rules, and resolve merge conflicts cleanly using Ours / Theirs actions or manual resolution markers.',
        c4Title: 'Multi-Select Staging, Hunk Control & Clear Error Modals',
        c4Desc:
          'Use Ctrl+Click and Ctrl+A to stage or resolve files in bulk. Commit with a unified composer, live progress bar, bypass-hooks toggle, and copyable Git diagnostic modals.',
        c4Opt1: 'Batch Selection',
        c4Opt2: 'Bypass Hooks',
        c4Opt3: 'Conflict Actions',
      },
      theme: {
        kicker: 'THEME ENGINE',
        title: 'Six Purpose-Built Light & Dark Themes with OS Sync',
        subtitle: 'Select any palette card to preview it live inside the interactive workbench above.',
        darkLabel: 'Dark',
        lightLabel: 'Light',
      },
      arch: {
        kicker: 'ARCHITECTURE & CLI',
        title: 'Lean Three-Tier Architecture & Local Build Commands',
        subtitle: 'Responsive UI scheduling on the surface, deterministic Rust native I/O underneath.',
        diagramLabel: 'SYSTEM TOPOLOGY',
        t1Name: 'UI Layer',
        t2Name: 'IPC Bridge',
        t3Name: 'Native Engine',
        cmd1: 'Clone repository and install dependencies',
        cmd2: 'Launch Tauri desktop app with hot reload',
        cmd3: 'Build production binary and installer',
      },
      footer: {
        license: 'Open sourced under GNU General Public License v3.0 (GPL-3.0)',
        releases: 'Releases',
      },
      common: {
        copy: 'Copy',
        copiedToast: 'Copied to clipboard',
        emailCopied: 'Contact email copied: caoluluu@163.com',
        changedFiles: 'Changed files',
      },
    },
  };

  // 纯虚构演示工程数据（orbital-synth）
  const LOCAL_BRANCHES = [
    { name: 'main', sha: 'c9f1a04', badge: 'HEAD' },
    { name: 'feat/audio-graph', sha: 'a4b7d21', badge: '+2' },
    { name: 'fix/shader-cache', sha: '5d78e02', badge: '' },
    { name: 'release/2.4', sha: '3b19f40', badge: '' },
  ];

  const REMOTE_BRANCHES = [
    { name: 'origin/main', sha: 'c9f1a04', badge: '' },
    { name: 'origin/feat/audio-graph', sha: 'a4b7d21', badge: '' },
    { name: 'origin/release/2.4', sha: '3b19f40', badge: '' },
  ];

  const COMMITS = [
    {
      sha: 'c9f1a04',
      refs: [{ label: 'main', remote: false }, { label: 'origin/main', remote: true }],
      msg: 'Merge feat/audio-graph: zero-alloc DSP ring buffer',
      author: 'Maren Lindholm',
      timeZh: '12 分钟前',
      timeEn: '12m ago',
      files: ['src/dsp/filter_bank.rs', 'src/audio/ring_buf.rs', 'Cargo.toml'],
    },
    {
      sha: 'a4b7d21',
      refs: [{ label: 'feat/audio-graph', remote: false }],
      msg: 'feat(dsp): SIMD biquad cascade filter bank',
      author: 'Kenji Takahashi',
      timeZh: '48 分钟前',
      timeEn: '48m ago',
      files: ['src/dsp/filter_bank.rs', 'benches/biquad_simd.rs'],
    },
    {
      sha: '8e2c519',
      refs: [],
      msg: 'perf(dsp): lock-free sample frame cursor',
      author: 'Soraia Mendes',
      timeZh: '2 小时前',
      timeEn: '2h ago',
      files: ['src/audio/ring_buf.rs'],
    },
    {
      sha: '5d78e02',
      refs: [{ label: 'fix/shader-cache', remote: false }],
      msg: 'fix(gpu): evict stale pipeline hash on resize',
      author: 'Hao Lin',
      timeZh: '4 小时前',
      timeEn: '4h ago',
      files: ['shaders/bloom_pass.wgsl', 'src/gpu/pipeline_cache.rs'],
    },
    {
      sha: '3b19f40',
      refs: [{ label: 'release/2.4', remote: false }, { label: 'origin/release/2.4', remote: true }],
      msg: 'chore(release): prepare v2.4.0 checksums',
      author: 'Devon Brooks',
      timeZh: '1 天前',
      timeEn: '1d ago',
      files: ['CHANGELOG.md', 'dist/manifest.json'],
    },
    {
      sha: '1f02c88',
      refs: [],
      msg: 'refactor(core): decouple audio scheduler tick',
      author: 'Maren Lindholm',
      timeZh: '2 天前',
      timeEn: '2d ago',
      files: ['src/core/scheduler.rs', 'src/core/mod.rs'],
    },
  ];

  const THEMES_META = [
    {
      id: 'obsidian-mach',
      mode: 'dark',
      zhName: '石墨引擎',
      zhSub: '航空炭黑与信号琥珀（默认）',
      enName: 'Obsidian Mach',
      enSub: 'Aviation charcoal with signal amber',
      swatches: ['#111317', '#1A1E26', '#F59E0B'],
    },
    {
      id: 'daylight-studio',
      mode: 'light',
      zhName: '极昼工作室',
      zhSub: '冷洁纸白与钴蓝钢印',
      enName: 'Daylight Studio',
      enSub: 'Crisp studio paper with cobalt blue',
      swatches: ['#F4F6F9', '#FFFFFF', '#2563EB'],
    },
    {
      id: 'abyssal-teal',
      mode: 'dark',
      zhName: '深海雷达',
      zhSub: '深海板岩与雷达青碧',
      enName: 'Abyssal Teal',
      enSub: 'Deep slate with radar teal',
      swatches: ['#0C1417', '#132024', '#14B8A6'],
    },
    {
      id: 'warm-parchment',
      mode: 'light',
      zhName: '京都宣纸',
      zhSub: '护眼暖宣与陶土朱棕',
      enName: 'Warm Parchment',
      enSub: 'Eye-care parchment with terracotta',
      swatches: ['#F5F1E8', '#FCF9F2', '#C2410C'],
    },
    {
      id: 'nordic-slate',
      mode: 'dark',
      zhName: '北欧霜雪',
      zhSub: '冷灰岩板与冰川天蓝',
      enName: 'Nordic Slate',
      enSub: 'Cool slate with glacier cyan',
      swatches: ['#1B202A', '#232A36', '#38BDF8'],
    },
    {
      id: 'emerald-carbon',
      mode: 'dark',
      zhName: '翠微终端',
      zhSub: '极客深碳与信号翠绿',
      enName: 'Emerald Carbon',
      enSub: 'Dark carbon with emerald green',
      swatches: ['#101513', '#171F1B', '#10B981'],
    },
  ];

  const state = {
    lang: 'zh',
    themeId: 'obsidian-mach',
    selectedBranch: 'main',
    selectedSha: 'c9f1a04',
    diffMode: 'split',
    cherryTimers: [],
    cherryRunning: false,
    toastTimer: null,
  };

  function getNested(obj, path) {
    return path.split('.').reduce((acc, part) => (acc && acc[part] !== undefined ? acc[part] : undefined), obj);
  }

  function t(key) {
    return getNested(I18N[state.lang], key) ?? key;
  }

  function showToast(msg) {
    const el = document.getElementById('siteToast');
    if (!el) return;
    el.textContent = msg;
    el.classList.add('is-visible');
    if (state.toastTimer) clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => {
      el.classList.remove('is-visible');
    }, 2200);
  }

  async function copyToClipboard(text, message) {
    try {
      await navigator.clipboard.writeText(text);
      showToast(message || t('common.copiedToast'));
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
      showToast(message || t('common.copiedToast'));
    }
  }

  function applyLanguage(lang) {
    state.lang = lang === 'en' ? 'en' : 'zh';
    document.documentElement.lang = state.lang === 'en' ? 'en' : 'zh-CN';
    document.title = t('pageTitle');
    try {
      localStorage.setItem('gitmach-site-lang', state.lang);
    } catch {
      // ignore
    }

    document.querySelectorAll('[data-lang-btn]').forEach((btn) => {
      btn.classList.toggle('is-active', btn.dataset.langBtn === state.lang);
    });

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const val = t(el.dataset.i18n);
      if (el.dataset.i18n === 'hero.title') {
        el.innerHTML = val;
      } else {
        el.textContent = val;
      }
    });

    document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
      el.setAttribute('placeholder', t(el.dataset.i18nPlaceholder));
    });

    renderBranches();
    renderCommits();
    renderDiff();
    renderCherryQueue(state.cherryRunning ? 'running' : 'idle');
    renderThemeCards();
  }

  function renderBranches() {
    const searchInput = document.getElementById('wbBranchSearch');
    const q = (searchInput ? searchInput.value : '').trim().toLowerCase();

    const localHost = document.getElementById('wbLocalBranches');
    const remoteHost = document.getElementById('wbRemoteBranches');
    if (!localHost || !remoteHost) return;

    const fill = (container, items) => {
      const filtered = items.filter((b) => b.name.toLowerCase().includes(q));
      container.innerHTML = '';
      if (filtered.length === 0) {
        const empty = document.createElement('div');
        empty.style.cssText = 'font-size:11px;padding:4px 7px;color:var(--st-muted);';
        empty.textContent = t('wb.noMatch');
        container.appendChild(empty);
        return;
      }
      filtered.forEach((b) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'wb-branch-btn' + (state.selectedBranch === b.name ? ' is-active' : '');
        const nameSpan = document.createElement('span');
        nameSpan.className = 'wb-branch-name';
        nameSpan.textContent = b.name;
        btn.appendChild(nameSpan);
        if (b.badge) {
          const badge = document.createElement('span');
          badge.className = 'wb-branch-badge';
          badge.textContent = b.badge;
          btn.appendChild(badge);
        }
        btn.addEventListener('click', () => {
          state.selectedBranch = b.name;
          state.selectedSha = b.sha;
          const label = document.getElementById('wbActiveBranchLabel');
          if (label) label.textContent = b.name;
          activateWorkbenchTab('graph');
          renderBranches();
          renderCommits();
        });
        container.appendChild(btn);
      });
    };

    fill(localHost, LOCAL_BRANCHES);
    fill(remoteHost, REMOTE_BRANCHES);
  }

  function renderCommits() {
    const rowsHost = document.getElementById('wbCommitRows');
    const detailHost = document.getElementById('wbCommitDetail');
    if (!rowsHost || !detailHost) return;

    rowsHost.innerHTML = '';
    COMMITS.forEach((c) => {
      const row = document.createElement('button');
      row.type = 'button';
      row.className = 'commit-row' + (state.selectedSha === c.sha ? ' is-active' : '');

      const left = document.createElement('div');
      left.className = 'commit-msg-wrap';

      c.refs.forEach((r) => {
        const chip = document.createElement('span');
        chip.className = 'commit-ref' + (r.remote ? ' is-remote' : '');
        chip.textContent = r.label;
        left.appendChild(chip);
      });

      const msg = document.createElement('span');
      msg.className = 'commit-msg';
      msg.textContent = c.msg;
      left.appendChild(msg);

      const meta = document.createElement('div');
      meta.className = 'commit-meta';
      meta.textContent = `${c.sha} · ${state.lang === 'en' ? c.timeEn : c.timeZh}`;

      row.appendChild(left);
      row.appendChild(meta);
      row.addEventListener('click', () => {
        state.selectedSha = c.sha;
        renderCommits();
      });
      rowsHost.appendChild(row);
    });

    const active = COMMITS.find((c) => c.sha === state.selectedSha) || COMMITS[0];
    const timeText = state.lang === 'en' ? active.timeEn : active.timeZh;
    detailHost.innerHTML = `
      <div class="detail-head">
        <span class="detail-title">${active.msg}</span>
        <span class="detail-sha">${active.sha}</span>
      </div>
      <div class="detail-sub">
        <span>${active.author}</span>
        <span>${timeText}</span>
        <span>${t('common.changedFiles')} (${active.files.length})</span>
      </div>
      <div class="detail-files">
        ${active.files.map((f) => `<span class="file-chip">${f}</span>`).join('')}
      </div>
    `;
  }

  function renderDiff() {
    const host = document.getElementById('wbDiffContainer');
    if (!host) return;

    if (state.diffMode === 'split') {
      host.innerHTML = `
        <div class="diff-split">
          <div class="diff-pane">
            <div class="diff-pane-head">${t('wb.diffOldHead')}</div>
            <div class="diff-line"><span class="diff-ln">41</span><span>pub fn process_block(&amp;mut self, buf: &amp;mut [f32]) {</span></div>
            <div class="diff-line is-del"><span class="diff-ln">42</span><span>  for <mark class="word-del">s in buf.iter_mut()</mark> {</span></div>
            <div class="diff-line is-del"><span class="diff-ln">43</span><span>    *s = <mark class="word-del">self.step_scalar(*s)</mark>;</span></div>
            <div class="diff-line"><span class="diff-ln">44</span><span>  }</span></div>
            <div class="diff-line"><span class="diff-ln">45</span><span>}</span></div>
          </div>
          <div class="diff-pane">
            <div class="diff-pane-head">${t('wb.diffNewHead')}</div>
            <div class="diff-line"><span class="diff-ln">41</span><span>pub fn process_block(&amp;mut self, buf: &amp;mut [f32]) {</span></div>
            <div class="diff-line is-add"><span class="diff-ln">42</span><span>  for <mark class="word-add">lane in buf.chunks_exact_mut(4)</mark> {</span></div>
            <div class="diff-line is-add"><span class="diff-ln">43</span><span>    <mark class="word-add">self.step_simd_f32x4(lane)</mark>;</span></div>
            <div class="diff-line"><span class="diff-ln">44</span><span>  }</span></div>
            <div class="diff-line"><span class="diff-ln">45</span><span>}</span></div>
          </div>
        </div>
      `;
    } else {
      host.innerHTML = `
        <div class="diff-split is-unified">
          <div class="diff-pane">
            <div class="diff-pane-head">${t('wb.diffUnifiedHead')} · @@ -41,5 +41,5 @@</div>
            <div class="diff-line"><span class="diff-ln">41</span><span> pub fn process_block(&amp;mut self, buf: &amp;mut [f32]) {</span></div>
            <div class="diff-line is-del"><span class="diff-ln">42</span><span>-  for <mark class="word-del">s in buf.iter_mut()</mark> {</span></div>
            <div class="diff-line is-del"><span class="diff-ln">43</span><span>-    *s = <mark class="word-del">self.step_scalar(*s)</mark>;</span></div>
            <div class="diff-line is-add"><span class="diff-ln">42</span><span>+  for <mark class="word-add">lane in buf.chunks_exact_mut(4)</mark> {</span></div>
            <div class="diff-line is-add"><span class="diff-ln">43</span><span>+    <mark class="word-add">self.step_simd_f32x4(lane)</mark>;</span></div>
            <div class="diff-line"><span class="diff-ln">44</span><span>   }</span></div>
            <div class="diff-line"><span class="diff-ln">45</span><span> }</span></div>
          </div>
        </div>
      `;
    }
  }

  function renderCherryQueue(stepStatuses) {
    const queueHost = document.getElementById('wbCherryQueue');
    if (!queueHost) return;
    const queueItems = [
      { order: 1, sha: '8e2c519', msg: 'perf(dsp): lock-free sample frame cursor' },
      { order: 2, sha: 'a4b7d21', msg: 'feat(dsp): SIMD biquad cascade filter bank' },
      { order: 3, sha: '5d78e02', msg: 'fix(gpu): evict stale pipeline hash on resize' },
    ];
    const statuses = Array.isArray(stepStatuses) ? stepStatuses : ['pending', 'pending', 'pending'];

    queueHost.innerHTML = '';
    queueItems.forEach((item, idx) => {
      const st = statuses[idx] || 'pending';
      const row = document.createElement('div');
      row.className = 'cp-item' + (st === 'done' ? ' is-done' : st === 'running' ? ' is-running' : '');
      const statusText = st === 'done' ? t('wb.cpDone') : st === 'running' ? t('wb.cpChecking') : t('wb.cpPending');
      row.innerHTML = `
        <div style="display:flex;align-items:center;gap:8px;min-width:0;">
          <span class="cp-order">${item.order}</span>
          <span class="mono" style="color:var(--st-accent);">${item.sha}</span>
          <span class="commit-msg">${item.msg}</span>
        </div>
        <span class="cp-status">${statusText}</span>
      `;
      queueHost.appendChild(row);
    });
  }

  function runCherryDemo() {
    const btn = document.getElementById('wbRunCherryBtn');
    const bar = document.getElementById('wbCherryBar');
    const log = document.getElementById('wbCherryLog');
    if (!bar || !log) return;

    state.cherryTimers.forEach((id) => clearTimeout(id));
    state.cherryTimers = [];
    state.cherryRunning = true;
    if (btn) btn.textContent = t('wb.cpRunning');

    const logs = t('wb.cpStepLog');
    bar.style.transform = 'scaleX(0.18)';
    log.textContent = logs[0];
    renderCherryQueue(['running', 'pending', 'pending']);

    state.cherryTimers.push(
      setTimeout(() => {
        bar.style.transform = 'scaleX(0.62)';
        log.textContent = logs[1];
        renderCherryQueue(['done', 'running', 'pending']);
      }, 650),
    );

    state.cherryTimers.push(
      setTimeout(() => {
        bar.style.transform = 'scaleX(0.88)';
        renderCherryQueue(['done', 'done', 'running']);
      }, 1300),
    );

    state.cherryTimers.push(
      setTimeout(() => {
        bar.style.transform = 'scaleX(1)';
        log.textContent = logs[2];
        renderCherryQueue(['done', 'done', 'done']);
        state.cherryRunning = false;
        if (btn) btn.textContent = t('wb.cpRun');
      }, 1900),
    );
  }

  function activateWorkbenchTab(tabName) {
    document.querySelectorAll('[data-wb-tab]').forEach((b) => {
      b.classList.toggle('is-active', b.dataset.wbTab === tabName);
    });
    document.querySelectorAll('[data-wb-panel]').forEach((p) => {
      p.classList.toggle('is-active', p.dataset.wbPanel === tabName);
    });
  }

  function setStageTheme(themeId) {
    state.themeId = themeId;
    const wb = document.getElementById('workbench');
    if (wb) wb.setAttribute('data-stage-theme', themeId);
    renderThemeDots();
    renderThemeCards();
  }

  function renderThemeDots() {
    const host = document.getElementById('wbThemeDots');
    if (!host) return;
    host.innerHTML = '';
    THEMES_META.forEach((th) => {
      const dot = document.createElement('button');
      dot.type = 'button';
      dot.className = 'theme-dot' + (state.themeId === th.id ? ' is-active' : '');
      dot.style.background = th.swatches[2];
      dot.title = state.lang === 'en' ? th.enName : th.zhName;
      dot.addEventListener('click', () => setStageTheme(th.id));
      host.appendChild(dot);
    });
  }

  function renderThemeCards() {
    const grid = document.getElementById('themeCardsGrid');
    if (!grid) return;
    grid.innerHTML = '';
    THEMES_META.forEach((th) => {
      const card = document.createElement('button');
      card.type = 'button';
      card.className = 'theme-card' + (state.themeId === th.id ? ' is-active' : '');
      const name = state.lang === 'en' ? th.enName : th.zhName;
      const sub = state.lang === 'en' ? th.enSub : th.zhSub;
      const modeLbl = th.mode === 'dark' ? t('theme.darkLabel') : t('theme.lightLabel');
      card.innerHTML = `
        <div>
          <div class="theme-card-name">
            <span>${name}</span>
            <span class="theme-mode-tag">${modeLbl}</span>
          </div>
          <div class="theme-card-sub">${sub}</div>
        </div>
        <div class="theme-swatches" aria-hidden="true">
          <span style="background:${th.swatches[0]}"></span>
          <span style="background:${th.swatches[1]}"></span>
          <span style="background:${th.swatches[2]}"></span>
        </div>
      `;
      card.addEventListener('click', () => setStageTheme(th.id));
      grid.appendChild(card);
    });
  }

  function initMmapDemo() {
    const host = document.getElementById('mmapBlocks');
    const slider = document.getElementById('mmapSlider');
    const label = document.getElementById('mmapOffsetLabel');
    if (!host || !slider || !label) return;

    const update = (pos) => {
      host.innerHTML = '';
      for (let i = 0; i < 12; i++) {
        const cell = document.createElement('div');
        cell.className = 'mmap-cell' + (i === pos || i === pos + 1 ? ' is-hot' : '');
        host.appendChild(cell);
      }
      const hex = (pos * 65536).toString(16).toUpperCase().padStart(8, '0');
      label.textContent = `0x${hex} · 64 KB window`;
    };

    update(Number(slider.value));
    slider.addEventListener('input', () => update(Number(slider.value)));
  }

  function initRebaseCycle() {
    const actions = ['pick', 'reword', 'squash', 'drop'];
    document.querySelectorAll('.rebase-action-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const current = btn.getAttribute('data-act') || 'pick';
        const next = actions[(actions.indexOf(current) + 1) % actions.length];
        btn.setAttribute('data-act', next);
        btn.textContent = next;
      });
    });
  }

  function initSpotlights() {
    document.querySelectorAll('[data-spotlight]').forEach((card) => {
      let rafPending = false;
      let mx = -300;
      let my = -300;
      card.addEventListener('pointermove', (e) => {
        const rect = card.getBoundingClientRect();
        mx = e.clientX - rect.left;
        my = e.clientY - rect.top;
        if (rafPending) return;
        rafPending = true;
        requestAnimationFrame(() => {
          card.style.setProperty('--mx', `${mx}px`);
          card.style.setProperty('--my', `${my}px`);
          rafPending = false;
        });
      });
    });
  }

  function initReveals() {
    const nodes = document.querySelectorAll('.reveal:not(.is-visible)');
    if (!('IntersectionObserver' in window)) {
      nodes.forEach((n) => n.classList.add('is-visible'));
      return;
    }
    const obs = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            obs.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12 },
    );
    nodes.forEach((n) => obs.observe(n));
  }

  function init() {
    const params = new URLSearchParams(window.location.search);
    const paramLang = params.get('lang');
    let savedLang = null;
    try {
      savedLang = localStorage.getItem('gitmach-site-lang');
    } catch {
      savedLang = null;
    }
    const initialLang = paramLang === 'en' || paramLang === 'zh' ? paramLang : savedLang || 'zh';

    document.querySelectorAll('[data-lang-btn]').forEach((btn) => {
      btn.addEventListener('click', () => applyLanguage(btn.dataset.langBtn));
    });

    document.querySelectorAll('[data-wb-tab]').forEach((btn) => {
      btn.addEventListener('click', () => activateWorkbenchTab(btn.dataset.wbTab));
    });

    const branchSearch = document.getElementById('wbBranchSearch');
    if (branchSearch) {
      branchSearch.addEventListener('input', renderBranches);
    }

    document.querySelectorAll('[data-diff-mode]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.diffMode = btn.dataset.diffMode;
        document.querySelectorAll('[data-diff-mode]').forEach((b) => {
          b.classList.toggle('is-active', b.dataset.diffMode === state.diffMode);
        });
        renderDiff();
      });
    });

    const cpBtn = document.getElementById('wbRunCherryBtn');
    if (cpBtn) cpBtn.addEventListener('click', runCherryDemo);

    document.querySelectorAll('[data-copy-cmd]').forEach((btn) => {
      btn.addEventListener('click', () => copyToClipboard(btn.dataset.copyCmd));
    });

    const emailBtn = document.getElementById('copyEmailBtn');
    if (emailBtn) {
      emailBtn.addEventListener('click', () => copyToClipboard('caoluluu@163.com', t('common.emailCopied')));
    }

    initMmapDemo();
    initRebaseCycle();
    initSpotlights();
    initReveals();
    renderThemeDots();
    applyLanguage(initialLang);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
