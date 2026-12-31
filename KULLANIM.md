# Kullanım (Türkçe)

Motorun iç adı `motor_rs`, komut da bu adla çalışır.

Sahne tarifleri `../motor/cekimler/*.js` içindedir (bu depoda yok). Köprü (`kopru/kayit.js`) planı başsız tarayıcıda kurar, sahneyi ve her alt karenin değişimini Rust'a akıtır; çizimi ekran kartında bu motor yapar.
Ara dosyalar `~/.cache/motor_rs/`. Derleme: `cargo build --release --offline` (sürümler `Cargo.lock` içinde kilitli).

## Kullanım
| İş | Komut |
|---|---|
| Tek kare | `motor_rs pamuk:dagUst --kare 48,60 --cik <klasör>` |
| Bütün film | `motor_rs film <liste.txt> --hedef <klasör>` (satır: `pamuk:dagUst`; durdurmak için `touch <klasör>/DUR`) |
| Yalnız değişeni çek | aynı komutu aynı klasöre yeniden ver: girdisi değişmeyen saniyeler çizilmez |
| Canlı önizleme | `motor_rs pamuk:dagUst --canli` → `http://127.0.0.1:8787/rs/canli.html` (yalnız bu bilgisayar) |
| Hileleri sına | `motor_rs film <liste.txt> --hedef <klasör> --sina`: 3 kareyi hilesiz de çizer, sınırı aşan hileyi o planda gevşetir ya da kapatır (`hile/<plan>.json`), sonraki çekim bunu kullanır |
| Hile haritası | `--harita`: yeşil gökyüzü, sarı önbellek, kırmızı gerçek |
| Kalite kipi | `--kalite` (tek kare ve film): havadan planda zemine gerçek taş ve geven, hızlı planda 24 alt kare. Daha yavaş |
| Kurguya ver | çekim klasörünü `kurgu.py`'ye göster: `KLIP=<motor klasörüne göre yol> python3 kurgu.py …`; motor `.kam.json` ses verisini de yazar |
| Yeni renk | `--renk` (varsayılan `0.35,0.7,1.2,0.22`: yerel kontrast, sıcak-soğuk ayrımı, parlama, canlılık). Parlama 2.5 olunca mavi bere mora kaçıyor |
| Zemin kabartması | `--kabart` (varsayılan 0.65; `--kalite` ile birlikte): yakın toprakta yükseklik haritasından gerçek derinlik ve taş gölgesi. 1.0 olunca kum tüylü duruyor |
| Uzak yamaç örtüsü | `--ortu` (varsayılan 1 = yoğunluk; `--kalite` ile birlikte): 55 m - 1,2 km arası çalı, geven ve tabaka taşı. Çalı kuzey yüzünde, dere yatağında ve uydunun yeşil gördüğü yerde; kaya eş yükselti sırasında. Üç ayrıntı kademesi (400 / 140 / 44 üçgen). Karda ve havadan planda kapalı |
| Kaya yüzeyi | `--kaya` (varsayılan 2.4; `--kalite` ile birlikte): iki ölçekte yükseklik haritasından çatlak ve pütür, 46 m ötede söner |
| Plana özel seçenek | Film listesinde satır sonuna yazılır: `pamuk:magaraIc --huzme 1,8` yalnız o planda geçer |
| Uzak örtü sınırı | `--ortuuzak <m>`: çalı ve taş bu mesafeden uzağa konmaz. Karşısında sisli dağ duvarı olan planda satır sonuna yazılır (tepeden, pusuUst, rpgSirt, sicrama, safakKol: 300) |
| Işık huzmesi | `--huzme <kararma>,<toz>`: yalnız kamera güneşe ya da aya bakarken ve gölge veren bir ağız varken işe yarar (magaraIc 1,8; sizma 1,2). Açık gündüz planında tepeleri siler, göğü kumlar; genel açılmaz |
| Gerçekçi kip | `--gercek`: düşük çözünürlükte çizer, kareleri zamanda biriktirip 1080p'ye büyütür; film tonlaması, gerçek insan yüzü, kumaş ve taranmış taş/çalı katmanları açılır |
| Yalnız kullanılan saniyeler | listede satır sonuna `--bas <sn> --kac <kare>`: plan ortasından başlar, kurguda görünmeyen kısım çizilmez. Başlangıç `.kam.json` içine `bas` olarak yazılır |
| Beden denetimi | `--denetim`: çizmeden herkesi ölçer (taban, denge, el-tüfek-gövde-engel iç içe geçmesi, sıçrama). Toplu tablo: `python3 arac/beden40.py <liste> <klasör> --en 20 --kol 3` |
| Çizimsiz hareket şeridi | `python3 arac/cubuk.py <plan> <çıktı.jpg> --bas 0.6 --son 1.8`: askerleri çöp adam olarak dizer, ekran kartı doluyken de çalışır |
| Hilesiz çekim | `--desen 0 --dumansiz` |
| Assembly ölçümü | `motor_rs asmolc`; kapatmak için `ASMSIZ=1` |

Çekim başında kod `<klasör>/kod` içine dondurulur: film sürerken tarif değişse de yarısı farklı çıkmaz.

## Hileler
- **Pişmiş gölge:** güneş plan boyunca sabit; duran her şeyin gölgesi bir kez hesaplanır, kare başına yalnız oyuncu ve araç.
- **Bir kez boya:** yüzey ışığı film karesi başına 3 kez hesaplanır (`--desen 3`), öteki alt kareler okur. Kenar yumuşatma ve hareket yine 12 alt karedir. Namlu ışığı değişince önbellek yenilenir.
- **Yalnız görünen set:** kamera ve gölgenin görmediği örnek, küme ve üçgen çizilmez.
- **Pişmiş duman ışığı:** dumanın iri şekli ve iç ışığı film karesi başına bir kez.
- **Kalabalık** (`kopru/kalabalik.js`): 4 asker gerçek yürüyüş kaydından bir adım döngüsü kaydeder, yüzlercesi farklı yer, boy ve fazda oynatır. Faz yoldan hesaplanır, ayak kaymaz; gövde yokuşa oturur. 15 m'den yakına konmaz. Örnek plan: `rs/deneme:tabur`.
- Yakındaki asker, silah, araç ve el her zaman gerçek çizilir.

## Lisans atfı
- Yüzey ışığı ve gölge kodunun bir bölümü three.js'ten uyarlanmıştır: MIT License, Copyright © 2010-2026 three.js authors. Tam metin: `THIRD_PARTY.md`.
- `ash` 0.38 (MIT / Apache-2.0), `libloading` 0.8 (ISC). Öteki Rust paketleri MIT / Apache-2.0.

## Denenip atılanlar
- Yakın yere 5 kat sık çim: yan yana fark seçilmedi, kayalık yamacı ezdi, karda tarlaya döndü.
- Set deposu: sıradaki planlar arkada kurulduğu için açılış süresi zaten bekletmiyor.
- Hacimli ışık, 2. deneme (yeni renklerle, 4 plan): yine fark yok; açık arazide gündüz havaya düşen gölge az. Gece ve far sahnesinde yeniden denenir.
- Hacimli ışık, 1. deneme (`--huzme <kararma>,<toz>`, kapalı): 6 planda belirgin iyi değil; toz payı güneşe karşı planı soldurdu.

## Dayanıklılık ve hata avı
- Film kipi sıradaki planı ancak ekran belleği yetiyorsa açar; düşen planı bir kez daha dener ve bunu özetinde söyler.
- Doku deposu `~/.cache/motor_rs/doku/`: 4 MB üstü dokular içeriğinin iziyle saklanır, silinirse kendiliğinden yeniden kurulur.
- `KAYDET=<dosya>` planın bütün paketini saklar, `--oynat <dosya>` tarayıcısız yeniden çeker. `KIRLET=1` boş belleği bilinen sayıyla doldurur. `motor_rs tut <MB>` ekran belleğini daraltır.
- Ekran kartı düşerse `ARIZA:` satırı hatalı adresi ve en yakın tamponu yazar.

## Uzun film planları (kopru/)
- `dag.js` + `arac/dag.c`: haritada yıllarla büyüyen dağ (`dagP`). `merdiven.js`: arazide taş basamaklar (`mer`). `tas.js`: kazınmış yazı ve harita (`levhaP`). `koy.js`: taş evli köy (`koyP`). `oda.js`: iç mekân (`icP`). `nesne.js`: kazan, sandalye, apartman boşluğu.
- Köşeleri gölgeleyicide yer değiştiren ağa `userData.oynak = 1` verilir. Verilmezse parçaları eski yerine göre elenir ve ağ delinir.
- Sahne içinde malzeme değiştirmek işlemez (malzemeler plan başında donar). İki ağ konur, `visible` ile değiştirilir.
