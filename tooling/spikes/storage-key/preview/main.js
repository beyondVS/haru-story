import { createApp, h, ref } from 'vue';

createApp({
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
      h('h1', 'S06 사진 검증'),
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
}).mount('#app');
