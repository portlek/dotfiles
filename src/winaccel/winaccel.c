// winaccel: Windows'un "İşaretçi hassasiyetini artır" (Enhance Pointer Precision)
// fare ivmesini Linux'ta uygular.
//
//   winaccel [--sensitivity 1..20] [--scale <ekran ölçeği>] [--debounce <ms>] /dev/input/eventN
//
// Fiziksel fareyi EVIOCGRAB ile yakalar (libinput/KWin artık onu görmez), her paketteki
// hareketi Windows 7/8/10/11'in hesabıyla işler ve "winaccel" adlı bir uinput sanal faresinden
// gönderir. Tuşlar, tekerlek ve diğer olaylar olduğu gibi geçer. KDE'de sanal farenin ivme
// profili "düz" (flat, hız 0) olmalı: 1 sayım = 1 piksel; bunu modül ayarlar.
//
// Windows'un hesabı (her USB paketi ayrı işlenir, yoklama hızı hesaba katılmaz; Windows'ta
// olduğu gibi 1000 Hz farede ivme 125 Hz'den farklı hissettirir):
//   m      = max(|dx|,|dy|) + min(|dx|,|dy|)/2            paketteki hareketin büyüklüğü (mickey)
//   x      = m / 3.5                                       SmoothMouseXCurve girişi
//   y      = eğri(x)                                       SmoothMouseYCurve'ten doğrusal ara değer
//   piksel = y * (96 * ölçek) / 150 * (hassasiyet / 10)    Windows 7+ 150'yi sabit kullanır
//   dx'    = dx * piksel / m + önceki kalan; sıfıra doğru kesilir, kesir sonraki pakete kalır
// Eğri: Windows varsayılanı (kayıt defteri HKCU\Control Panel\Mouse, 16.16 sabit nokta).
//
// --debounce: yandaki geri tuşu (BTN_SIDE) bırakıldıktan sonra bu süre dolmadan gelen basış, switch
// sekmesi sayılıp bırakmasıyla birlikte yutulur. Süre bırakmadan ölçülür: tuş uzun basılıp bırakılırken
// oluşan sekme de yakalanır. İlk basış hiç gecikmez. 0 = kapalı.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/input.h>
#include <linux/uinput.h>
#include <math.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>

#define NAME    "winaccel"
#define VENDOR  0x1209  // pid.codes
#define PRODUCT 0x0001

#define BITS_PER_LONG (sizeof(long) * 8)
#define NLONGS(n) (((n) + BITS_PER_LONG - 1) / BITS_PER_LONG)
#define TEST_BIT(b, a) (((a)[(b) / BITS_PER_LONG] >> ((b) % BITS_PER_LONG)) & 1UL)

// Windows varsayılan SmoothMouseXCurve / SmoothMouseYCurve (16.16 sabit nokta)
static const double curve_x[5] = {
    0x00000000 / 65536.0, 0x00006E15 / 65536.0, 0x00014000 / 65536.0,
    0x0003DC29 / 65536.0, 0x00280000 / 65536.0,
};
static const double curve_y[5] = {
    0x00000000 / 65536.0, 0x000111FD / 65536.0, 0x00042400 / 65536.0,
    0x0012FC00 / 65536.0, 0x01BBC000 / 65536.0,
};

static volatile sig_atomic_t stop;
static void on_signal(int sig) { (void)sig; stop = 1; }

static void die(const char *what) {
    fprintf(stderr, NAME ": %s: %s\n", what, strerror(errno));
    exit(1);
}

// Eğri parçalı doğrusal; son noktadan sonra son parça uzatılır.
static double curve(double x) {
    int i = 1;
    while (i < 4 && x > curve_x[i]) i++;
    double x0 = curve_x[i - 1], x1 = curve_x[i], y0 = curve_y[i - 1], y1 = curve_y[i];
    return y0 + (x - x0) * (y1 - y0) / (x1 - x0);
}

// Bir paketin (dx, dy) hareketini Windows hesabıyla piksele çevirir; kesir kısmı rem'de kalır.
static void accelerate(int dx, int dy, double out_factor, double rem[2], int out[2]) {
    int ax = abs(dx), ay = abs(dy);
    double m = (ax > ay ? ax : ay) + (ax > ay ? ay : ax) / 2.0;
    double gain = m ? curve(m / 3.5) * out_factor / m : 0;
    double fx = dx * gain + rem[0], fy = dy * gain + rem[1];
    out[0] = (int)trunc(fx);
    out[1] = (int)trunc(fy);
    rem[0] = fx - out[0];
    rem[1] = fy - out[1];
}

struct debounce {
    long long released;  // son (yutulanlar dahil) bırakma anı, µs
    int seen, drop;      // seen: en az bir bırakma görüldü; drop: şu anki basış yutuldu
};

// Tuş olayı (value 1 = basış, 0 = bırakma) sekmeyse 1 döner; now ve window µs.
static int is_bounce(struct debounce *d, int value, long long now, long long window) {
    if (value == 1) d->drop = d->seen && now - d->released < window;
    int drop = d->drop;
    if (value == 0) {
        d->released = now;
        d->seen = 1;
        d->drop = 0;
    }
    return drop;
}

#ifndef WINACCEL_NO_MAIN
static void emit(int fd, int type, int code, int value) {
    struct input_event ev = {.type = type, .code = code, .value = value};
    if (write(fd, &ev, sizeof ev) != sizeof ev) die("uinput yazılamadı");
}

static void copy_bits(int in, int out, int type, int max, unsigned long setbit) {
    unsigned long bits[NLONGS(KEY_CNT)] = {0};
    if (ioctl(in, EVIOCGBIT(type, max), bits) < 0) return;
    for (int c = 0; c < max; c++)
        if (TEST_BIT(c, bits)) ioctl(out, setbit, c);
}

static int create_uinput(int in) {
    int out = open("/dev/uinput", O_WRONLY | O_CLOEXEC);
    if (out < 0) die("/dev/uinput açılamadı");

    unsigned long types[NLONGS(EV_CNT)] = {0};
    if (ioctl(in, EVIOCGBIT(0, EV_MAX), types) < 0) die("olay türleri okunamadı");
    if (!TEST_BIT(EV_REL, types)) { fprintf(stderr, NAME ": göreli hareket yok, fare değil\n"); exit(2); }

    static const int pass[] = {EV_KEY, EV_REL, EV_ABS, EV_MSC};
    static const struct { int max; unsigned long set; } info[] = {
        [EV_KEY] = {KEY_MAX, UI_SET_KEYBIT}, [EV_REL] = {REL_MAX, UI_SET_RELBIT},
        [EV_ABS] = {ABS_MAX, UI_SET_ABSBIT}, [EV_MSC] = {MSC_MAX, UI_SET_MSCBIT},
    };
    for (size_t i = 0; i < sizeof pass / sizeof *pass; i++) {
        int t = pass[i];
        if (!TEST_BIT(t, types)) continue;
        ioctl(out, UI_SET_EVBIT, t);
        copy_bits(in, out, t, info[t].max, info[t].set);
    }

    unsigned long props[NLONGS(INPUT_PROP_CNT)] = {0};
    if (ioctl(in, EVIOCGPROP(sizeof props), props) >= 0)
        for (int p = 0; p < INPUT_PROP_CNT; p++)
            if (TEST_BIT(p, props)) ioctl(out, UI_SET_PROPBIT, p);

    if (TEST_BIT(EV_ABS, types)) {
        unsigned long abs[NLONGS(ABS_CNT)] = {0};
        ioctl(in, EVIOCGBIT(EV_ABS, ABS_MAX), abs);
        for (int c = 0; c < ABS_CNT; c++) {
            if (!TEST_BIT(c, abs)) continue;
            struct uinput_abs_setup s = {.code = c};
            if (ioctl(in, EVIOCGABS(c), &s.absinfo) == 0) ioctl(out, UI_ABS_SETUP, &s);
        }
    }

    // Tüm sanal fareler aynı ad/kimlikle çıkar; KDE'deki "düz ivme" ayarı tek bir girişle hepsine uyar.
    struct uinput_setup setup = {.id = {.bustype = BUS_VIRTUAL, .vendor = VENDOR, .product = PRODUCT}};
    snprintf(setup.name, sizeof setup.name, NAME);
    if (ioctl(out, UI_DEV_SETUP, &setup) < 0) die("UI_DEV_SETUP");
    if (ioctl(out, UI_DEV_CREATE) < 0) die("UI_DEV_CREATE");
    return out;
}

int main(int argc, char **argv) {
    double sensitivity = 10, scale = 1, debounce_ms = 0;
    const char *path = NULL;
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--sensitivity") && i + 1 < argc) sensitivity = atof(argv[++i]);
        else if (!strcmp(argv[i], "--scale") && i + 1 < argc) scale = atof(argv[++i]);
        else if (!strcmp(argv[i], "--debounce") && i + 1 < argc) debounce_ms = atof(argv[++i]);
        else if (argv[i][0] != '-' && !path) path = argv[i];
        else { fprintf(stderr, "kullanım: " NAME " [--sensitivity 1..20] [--scale 1.0] [--debounce ms] /dev/input/eventN\n"); return 2; }
    }
    if (!path || sensitivity < 1 || sensitivity > 20 || scale <= 0 || debounce_ms < 0) {
        fprintf(stderr, "kullanım: " NAME " [--sensitivity 1..20] [--scale 1.0] [--debounce ms] /dev/input/eventN\n");
        return 2;
    }
    // Windows 7+: imleç hızı kaydırıcısı (MouseSensitivity 1..20, varsayılan 10 = orta çentik)
    // ivme açıkken çıkışı hassasiyet/10 ile çarpar. Ekran ölçeği %100'de 96 DPI.
    const double out_factor = 96.0 * scale / 150.0 * (sensitivity / 10.0);

    int in = open(path, O_RDONLY | O_CLOEXEC);
    if (in < 0) die(path);
    char devname[256] = "?";
    ioctl(in, EVIOCGNAME(sizeof devname), devname);
    if (!strncmp(devname, NAME, strlen(NAME))) return 0;  // kendi sanal faremiz

    int out = create_uinput(in);
    usleep(200000);  // sanal fare libinput'a eklensin, sonra fiziksel fareyi bırakmadan önce yakala
    if (ioctl(in, EVIOCGRAB, 1) < 0) die("fare yakalanamadı (EVIOCGRAB)");

    // Olay zamanları saat ayarından etkilenmesin
    int clk = CLOCK_MONOTONIC;
    if (ioctl(in, EVIOCSCLOCKID, &clk) < 0) die("EVIOCSCLOCKID");

    struct sigaction sa = {.sa_handler = on_signal};
    sigaction(SIGTERM, &sa, NULL);
    sigaction(SIGINT, &sa, NULL);
    fprintf(stderr, NAME ": %s (%s) -> hassasiyet %g, ölçek %g, geri tuşu filtresi %g ms\n",
            devname, path, sensitivity, scale, debounce_ms);

    int dx = 0, dy = 0, o[2];
    double rem[2] = {0, 0};
    struct debounce back = {0};
    struct input_event evs[64];
    while (!stop) {
        ssize_t n = read(in, evs, sizeof evs);
        if (n < 0) {
            if (errno == EINTR) continue;
            if (errno == ENODEV) break;  // fare çıkarıldı
            die("okuma hatası");
        }
        for (size_t i = 0; i < (size_t)n / sizeof *evs; i++) {
            struct input_event *ev = &evs[i];
            if (ev->type == EV_REL && ev->code == REL_X) { dx += ev->value; continue; }
            if (ev->type == EV_REL && ev->code == REL_Y) { dy += ev->value; continue; }
            if (ev->type == EV_KEY && ev->code == BTN_SIDE) {
                long long now = ev->input_event_sec * 1000000LL + ev->input_event_usec;
                long long gap = now - back.released;
                if (is_bounce(&back, ev->value, now, (long long)(debounce_ms * 1000))) {
                    if (ev->value == 1)
                        fprintf(stderr, NAME ": geri tuşu sekmesi yutuldu (%.1f ms)\n", gap / 1000.0);
                    continue;
                }
            }
            if (ev->type == EV_SYN && ev->code == SYN_REPORT && (dx || dy)) {
                accelerate(dx, dy, out_factor, rem, o);
                if (o[0]) emit(out, EV_REL, REL_X, o[0]);
                if (o[1]) emit(out, EV_REL, REL_Y, o[1]);
                dx = dy = 0;
            } else if (ev->type == EV_SYN && ev->code == SYN_DROPPED) {
                dx = dy = 0;
                continue;
            }
            if (write(out, ev, sizeof *ev) != sizeof *ev) die("uinput yazılamadı");
        }
    }

    ioctl(in, EVIOCGRAB, 0);
    ioctl(out, UI_DEV_DESTROY);
    return 0;
}
#endif
