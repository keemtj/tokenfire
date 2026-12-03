# tokenfire 불꽃 스프라이트

## 모닥불 배경

- `scene.json`은 282×75칸을 3배로 그려 846×225px 배경을 만든다. 남색 밤과 보랏빛 황혼에 같은 레이어를 쓰며, 왼쪽 모닥불 주변은 두 가지 따뜻한 색으로 디더링했다.
- 오른쪽 `text_box`에는 작은 별 여섯 개만 배치했다. `A`, `B`, `C`는 반짝임 위상이 다른 별 그룹이고, `S`는 가끔 나타나는 별똥별이다.
- `python3 design/sprites/render_scene_preview.py`를 실행하면 토치 Lv.6의 첫 프레임을 합성해 `scene_preview.svg`에 밤과 황혼 순서로 저장한다.

## TOCHI와 BURNIE

토치(`tochi.json`)는 주황 불꽃 소년, 버니(`burnie.json`)는 연분홍 불꽃 소녀다. 둘은 불꽃의 윤곽과 발 모양, 표정과 움직임을 공유한다. 버니는 잠든 큐브일 때부터 장밋빛 타원형 볼터치와 노란 매듭의 연보라 리본을 단다. 눈은 토치와 같다(속눈썹 없음). 리본 폭은 3~5픽셀로, 머리띠와 이마 무늬가 보이도록 단계마다 자리를 잡았다. 라이트 테마에서는 짙은 자두색 외곽선과 톤을 낮춘 장밋빛 테두리가 크림색 배경 위에서 연분홍 불꽃을 또렷하게 감싼다.

| 단계 | 이름 | 한눈에 보이는 특징 |
| --- | --- | --- |
| 0 | Cold Cinder | 눈을 감고 잠든 각진 큐브 |
| 1 | First Spark | 작은 두 발로 선 한 줄기 불씨 |
| 2 | Wickglow | 고리처럼 말린 불꽃 끝 |
| 3 | Tinderflame | 두 갈래로 갈라진 심지 |
| 4 | Hearthlight | 한쪽 눈을 찡긋하며 내민 혀 |
| 5 | High Bonfire | 나뭇결이 새겨진 큼직한 장작 신발 |
| 6 | Beaconfire | 이마를 감싸고 옆에서 묶은 머리띠 |
| 7 | Wildblaze | 눈을 접고 입을 활짝 연 웃음 |
| 8 | Dawnflare | 이마에서 네 갈래로 빛나는 별 |
| 9 | Sunburst | 불꽃 안에 맺힌 하트 무늬 |
| 10 | Nova Bloom | 꽃잎처럼 펼쳐진 불꽃과 가운데 핀 꽃 |

`python3 -B design/sprites/render_mascots_preview.py`로 `mascots_preview.svg`를 다시 만든다. 위에서부터 토치 라이트·다크, 버니 라이트·다크 순서다.
