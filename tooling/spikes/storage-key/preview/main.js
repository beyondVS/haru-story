import { invoke } from '@tauri-apps/api/core';
import { createApp, h, onMounted, onUnmounted, reactive, ref } from 'vue';

const RuntimePreview = {
  setup() {
    const paths = reactive([
      { id: 'rust', title: 'Rust에서 변환', state: 'pending', src: '', bytes: 0, message: '' },
      { id: 'javascript', title: 'WebView에서 JavaScript로 변환', state: 'pending', src: '', bytes: 0, message: '' },
      { id: 'direct', title: 'WebView에서 HEIC 원본 직접 표시', state: 'pending', src: '', bytes: 0, message: '' },
    ]);
    const [rust, javascript, direct] = paths;
    let active = true;

    async function show(path, read) {
      try {
        const { image, receivedBytes } = await read();
        if (active) {
          path.bytes = receivedBytes;
          path.src = URL.createObjectURL(image);
        }
      } catch (error) {
        path.state = 'error';
        path.message = `실패 — ${error?.message ?? String(error)}`;
      }
    }

    onMounted(() => {
      const original = invoke('s06_original_heic')
        .then((bytes) => new Blob([bytes], { type: 'image/heic' }));

      void show(rust, async () => {
        const png = await invoke('s06_rust_png');
        return { image: new Blob([png], { type: 'image/png' }), receivedBytes: png.byteLength };
      });
      void show(javascript, async () => {
        const heic = await original;
        const { heicTo } = await import('heic-to/csp');
        const png = await heicTo({ blob: heic, type: 'image/png' });
        return { image: png, receivedBytes: heic.size };
      });
      void show(direct, async () => {
        const heic = await original;
        return { image: heic, receivedBytes: heic.size };
      });
    });

    onUnmounted(() => {
      active = false;
      for (const path of paths) {
        if (path.src) {
          URL.revokeObjectURL(path.src);
        }
      }
    });

    return () => h('section', [
      h('h1', 'S06 HEIC 미리보기'),
      h('p', '같은 합성 HEIC로 비교합니다. 예상 크기는 40×64이며 방향 표식은 왼쪽 위부터 파랑, 빨강, 노랑, 초록입니다.'),
      h('div', { class: 'preview-grid' }, paths.map((path) => h('section', {
        key: path.id, class: 'preview-card', id: path.id, 'data-state': path.state,
      }, [
        h('h2', path.title),
        h('p', { role: 'status' }, path.message || '사진을 읽는 중'),
        path.bytes > 0 && h('p', `IPC로 받은 ${path.id === 'rust' ? 'PNG' : 'HEIC'} ${path.bytes}바이트`),
        path.src && h('img', {
          src: path.src,
          alt: `${path.title} 결과의 방향 표식`,
          hidden: path.state === 'unsupported' || path.state === 'error',
          onLoad: ({ currentTarget: image }) => {
            path.state = 'loaded';
            path.message = `표시 성공 — ${image.naturalWidth}×${image.naturalHeight}`;
          },
          onError: () => {
            path.state = path.id === 'direct' ? 'unsupported' : 'error';
            path.message = path.id === 'direct'
              ? '이 HEIC 원본을 직접 표시하지 못했습니다.'
              : '변환한 PNG를 표시하지 못했습니다.';
          },
        }),
      ]))),
    ]);
  },
};

const CliPreview = {
  setup() {
    const photos = ref([]);
    const failure = ref('');
    const pending = ref(true);

    fetch('./results.json')
      .then(async (response) => {
        if (!response.ok) {
          throw new Error('S06 결과 파일을 열 수 없습니다.');
        }
        photos.value = await response.json();
      })
      .catch((error) => {
        failure.value = error.message;
      })
      .finally(() => {
        pending.value = false;
      });

    return () => [
      h('h2', 'CLI 관리 사본 재열람 결과'),
      pending.value && h('p', { role: 'status' }, '결과를 읽는 중'),
      failure.value && h('p', { role: 'alert' }, failure.value),
      h('ul', photos.value.map((photo) =>
        h('li', { key: photo.format }, [
          h('h2', photo.format.toUpperCase()),
          photo.error
            ? h('p', { role: 'alert' }, photo.error)
            : h('img', {
                src: photo.preview,
                alt: `${photo.format.toUpperCase()} 복원 사진의 방향 표식`,
                onError: () => {
                  photo.error = '미리보기 PNG를 열 수 없습니다.';
                },
              }),
        ]),
      )),
    ];
  },
};

createApp({
  render: () => [h(RuntimePreview), __S06_CLI_REPORT__ && h(CliPreview)],
}).mount('#app');
