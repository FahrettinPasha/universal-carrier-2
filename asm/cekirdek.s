# motor_rs assembly çekirdekleri (x86-64, AVX2 + FMA + BMI2, System V çağrı düzeni, intel yazımı).
# Her birinin düz Rust eşi src/asm.rs içindedir; doğruluk ölçüsü odur.

.section .rodata.motor_rs, "a"
.balign 32
# Catmull-Rom ağırlıkları: w = k0 + t (k1 + t (k2 + t k3))
mrs_k0: .double 0.0, 1.0, 0.0, 0.0
mrs_k1: .double -0.5, 0.0, 0.5, 0.0
mrs_k2: .double 1.0, -2.5, 2.0, -0.5
mrs_k3: .double -0.5, 1.5, -1.5, 0.5
mrs_6:  .double 6.0, 6.0, 6.0, 6.0
mrs_15: .double 15.0, 15.0, 15.0, 15.0
mrs_10: .double 10.0, 10.0, 10.0, 10.0
mrs_px: .long 73856093, 73856093, 73856093, 73856093
mrs_py: .long 19349663, 19349663, 19349663, 19349663
mrs_ff: .long 65535, 65535, 65535, 65535
mrs_im: .long 0x80000000
.balign 8
mrs_bir: .quad 0x0101010101010101
mrs_b255: .float 255.0
mrs_i1: .long 1
mrs_enc: .float 65504.0
mrs_1f: .float 1.0

.text
# mrs_taban(x: *f64 rdi, y: *f64 rsi, uw: *f64 rdx, cik: *f64 rcx, n r8, t: *Tb r9)
# iki yönlü kübik yükseklik; satırın dört komşusu tek yüklemeyle alınır. hs boş değilse iki harita uw kadar karışır.
.globl mrs_taban
.balign 32
mrs_taban:
    test r8, r8
    jz 9f
    push rbx
    push rbp
    push r12
    push r13
    mov r12, [r9]            # h
    mov r13, [r9 + 8]        # hs
    vmovddup xmm14, [r9 + 16] # carp
    vmovddup xmm15, [r9 + 24] # kay
    mov rbx, [r9 + 32]       # N
    lea rbp, [rbx + rbx*2]
    shl rbx, 2               # bir satır (bayt)
    shl rbp, 2               # üç satır
    vmovapd ymm10, [rip + mrs_k0]
    vmovapd ymm11, [rip + mrs_k1]
    vmovapd ymm12, [rip + mrs_k2]
    vmovapd ymm13, [rip + mrs_k3]
    xor eax, eax
.balign 16
2:  vmovsd xmm0, [rdi + rax*8]
    vmovhpd xmm0, xmm0, [rsi + rax*8]
    vfmadd213pd xmm0, xmm14, xmm15      # [u, v]
    vroundpd xmm1, xmm0, 9
    vsubpd xmm0, xmm0, xmm1             # [a, b]
    vcvttpd2dq xmm1, xmm1
    vmovd r10d, xmm1
    vpextrd r11d, xmm1, 1
    movsxd r10, r10d
    movsxd r11, r11d
    dec r11
    imul r11, rbx                       # (j-1) satırı, bayt
    lea r11, [r11 + r10*4 - 4]
    vbroadcastsd ymm2, xmm0             # a
    vpermpd ymm3, ymm0, 0x55            # b
    vmovapd ymm4, ymm13
    vmovapd ymm5, ymm13
    vfmadd213pd ymm4, ymm2, ymm12
    vfmadd213pd ymm5, ymm3, ymm12
    vfmadd213pd ymm4, ymm2, ymm11
    vfmadd213pd ymm5, ymm3, ymm11
    vfmadd213pd ymm4, ymm2, ymm10       # yatay ağırlıklar
    vfmadd213pd ymm5, ymm3, ymm10       # dikey ağırlıklar
    lea r10, [r12 + r11]
    vcvtps2pd ymm6, [r10]
    vcvtps2pd ymm7, [r10 + rbx]
    vcvtps2pd ymm8, [r10 + rbx*2]
    vcvtps2pd ymm9, [r10 + rbp]
    test r13, r13
    jz 3f
    lea r10, [r13 + r11]
    vbroadcastsd ymm3, [rdx + rax*8]
    vcvtps2pd ymm0, [r10]
    vcvtps2pd ymm1, [r10 + rbx]
    vsubpd ymm0, ymm0, ymm6
    vsubpd ymm1, ymm1, ymm7
    vfmadd231pd ymm6, ymm0, ymm3
    vfmadd231pd ymm7, ymm1, ymm3
    vcvtps2pd ymm0, [r10 + rbx*2]
    vcvtps2pd ymm1, [r10 + rbp]
    vsubpd ymm0, ymm0, ymm8
    vsubpd ymm1, ymm1, ymm9
    vfmadd231pd ymm8, ymm0, ymm3
    vfmadd231pd ymm9, ymm1, ymm3
3:  vpermpd ymm0, ymm5, 0x00
    vpermpd ymm1, ymm5, 0x55
    vpermpd ymm2, ymm5, 0xAA
    vpermpd ymm3, ymm5, 0xFF
    vmulpd ymm6, ymm6, ymm0
    vfmadd231pd ymm6, ymm7, ymm1
    vfmadd231pd ymm6, ymm8, ymm2
    vfmadd231pd ymm6, ymm9, ymm3
    vmulpd ymm6, ymm6, ymm4
    vextractf128 xmm7, ymm6, 1
    vaddpd xmm6, xmm6, xmm7
    vunpckhpd xmm7, xmm6, xmm6
    vaddsd xmm6, xmm6, xmm7
    vmovsd [rcx + rax*8], xmm6
    inc rax
    cmp rax, r8
    jb 2b
    pop r13
    pop r12
    pop rbp
    pop rbx
    vzeroupper
9:  ret

# mrs_gur(x: *f64 rdi, y: *f64 rsi, p: *f32 rdx, cik: *f64 rcx, n r8)   n dördün katı
# değer gürültüsü: dört köşe tablodan, beşinci dereceden yumuşatma
.globl mrs_gur
.balign 32
mrs_gur:
    test r8, r8
    jz 9f
    vmovdqa xmm13, [rip + mrs_px]
    vmovdqa xmm14, [rip + mrs_py]
    vmovdqa xmm15, [rip + mrs_ff]
    xor eax, eax
.balign 16
2:  vmovupd ymm0, [rdi + rax*8]
    vmovupd ymm1, [rsi + rax*8]
    vroundpd ymm2, ymm0, 9
    vroundpd ymm3, ymm1, 9
    vsubpd ymm0, ymm0, ymm2             # u
    vsubpd ymm1, ymm1, ymm3             # v
    vcvttpd2dq xmm2, ymm2
    vcvttpd2dq xmm3, ymm3
    vpmulld xmm2, xmm2, xmm13           # x sağlaması (i)
    vpmulld xmm3, xmm3, xmm14           # y sağlaması (j)
    vpaddd xmm4, xmm2, xmm13            # i+1
    vpaddd xmm5, xmm3, xmm14            # j+1
    vpxor xmm6, xmm2, xmm3              # a
    vpxor xmm7, xmm4, xmm3              # b
    vpxor xmm8, xmm2, xmm5              # c
    vpxor xmm9, xmm4, xmm5              # d
    vpsrld xmm6, xmm6, 7
    vpsrld xmm7, xmm7, 7
    vpsrld xmm8, xmm8, 7
    vpsrld xmm9, xmm9, 7
    vpand xmm6, xmm6, xmm15
    vpand xmm7, xmm7, xmm15
    vpand xmm8, xmm8, xmm15
    vpand xmm9, xmm9, xmm15
    # yumuşatma
    vmovapd ymm10, [rip + mrs_6]
    vmovapd ymm11, [rip + mrs_6]
    vfmsub213pd ymm10, ymm0, [rip + mrs_15]
    vfmsub213pd ymm11, ymm1, [rip + mrs_15]
    vfmadd213pd ymm10, ymm0, [rip + mrs_10]
    vfmadd213pd ymm11, ymm1, [rip + mrs_10]
    vmulpd ymm12, ymm0, ymm0
    vmulpd ymm0, ymm12, ymm0
    vmulpd ymm12, ymm1, ymm1
    vmulpd ymm1, ymm12, ymm1
    vmulpd ymm0, ymm0, ymm10
    vmulpd ymm1, ymm1, ymm11
    # tablo
    vpcmpeqd xmm12, xmm12, xmm12
    vgatherdps xmm2, [rdx + xmm6*4], xmm12
    vpcmpeqd xmm12, xmm12, xmm12
    vgatherdps xmm3, [rdx + xmm7*4], xmm12
    vpcmpeqd xmm12, xmm12, xmm12
    vgatherdps xmm4, [rdx + xmm8*4], xmm12
    vpcmpeqd xmm12, xmm12, xmm12
    vgatherdps xmm5, [rdx + xmm9*4], xmm12
    vcvtps2pd ymm2, xmm2
    vcvtps2pd ymm3, xmm3
    vcvtps2pd ymm4, xmm4
    vcvtps2pd ymm5, xmm5
    vsubpd ymm3, ymm3, ymm2             # b-a
    vsubpd ymm5, ymm5, ymm4             # d-c
    vfmadd231pd ymm2, ymm3, ymm0        # alt kenar
    vfmadd231pd ymm4, ymm5, ymm0        # üst kenar
    vsubpd ymm4, ymm4, ymm2
    vfmadd231pd ymm2, ymm4, ymm1
    vmovupd [rcx + rax*8], ymm2
    add rax, 4
    cmp rax, r8
    jb 2b
    vzeroupper
9:  ret

# mrs_ele(x rdi, y rsi, z rdx, r rcx: *f32, d: *[[f32; 4]; 6] r8, o: *u8 r9, enaz xmm0, n [rsp+8])   n sekizin katı
# 8 küreyi 6 düzleme sorar; o[i] |= görünür. Sekizi birden elendiyse kalan düzlemlere bakmaz.
.globl mrs_ele
.balign 32
mrs_ele:
    mov r10, [rsp + 8]
    test r10, r10
    jz 9f
    vbroadcastss ymm15, xmm0
    vbroadcastss ymm14, [rip + mrs_im]
    mov r11, [rip + mrs_bir]
    xor eax, eax
.balign 16
2:  vmovups ymm1, [rdi + rax*4]
    vmovups ymm2, [rsi + rax*4]
    vmovups ymm3, [rdx + rax*4]
    vmovups ymm4, [rcx + rax*4]
    vcmpps ymm5, ymm4, ymm15, 13        # r >= enaz
    vxorps ymm4, ymm4, ymm14            # -r
.set mrs_q, 0
.rept 6
    vbroadcastss ymm6, [r8 + mrs_q + 12]
    vbroadcastss ymm7, [r8 + mrs_q]
    vbroadcastss ymm8, [r8 + mrs_q + 4]
    vbroadcastss ymm9, [r8 + mrs_q + 8]
    vfmadd231ps ymm6, ymm1, ymm7
    vfmadd231ps ymm6, ymm2, ymm8
    vfmadd231ps ymm6, ymm3, ymm9
    vcmpps ymm6, ymm6, ymm4, 13
    vandps ymm5, ymm5, ymm6
.if (mrs_q == 16) || (mrs_q == 48)
    vtestps ymm5, ymm5
    jz 3f
.endif
.set mrs_q, mrs_q + 16
.endr
    vextractf128 xmm6, ymm5, 1
    vpackssdw xmm5, xmm5, xmm6
    vpacksswb xmm5, xmm5, xmm5
    vmovq r10, xmm5
    and r10, r11
    or [r9 + rax], r10
3:  add rax, 8
    cmp rax, [rsp + 8]
    jb 2b
    vzeroupper
9:  ret

# mrs_rgbe(r rdi, g rsi, b rdx, e rcx: *u8, cik: *[u16; 4] r8, n r9)   n sekizin katı
# gökyüzü resmi: ortak üslü 8 bit renkten yarım kayan noktaya (three.js RGBELoader ile aynı: c * 2^(e-128) / 255, en çok 65504)
.globl mrs_rgbe
.balign 32
mrs_rgbe:
    test r9, r9
    jz 9f
    vbroadcastss ymm15, [rip + mrs_b255]
    vbroadcastss ymm14, [rip + mrs_enc]
    vbroadcastss ymm13, [rip + mrs_1f]
    vcvtps2ph xmm12, ymm13, 0
    vpbroadcastd ymm11, [rip + mrs_i1]
    xor eax, eax
.balign 16
2:  vpmovzxbd ymm0, [rcx + rax]
    vpmovzxbd ymm1, [rdi + rax]
    vpmovzxbd ymm2, [rsi + rax]
    vpmovzxbd ymm3, [rdx + rax]
    vpsubusw ymm0, ymm0, ymm11
    vpslld ymm4, ymm0, 23               # 2^(e-128); e<2 ise 0
    vcvtdq2ps ymm1, ymm1
    vcvtdq2ps ymm2, ymm2
    vcvtdq2ps ymm3, ymm3
    vmulps ymm1, ymm1, ymm4
    vdivps ymm1, ymm1, ymm15
    vmulps ymm2, ymm2, ymm4
    vdivps ymm2, ymm2, ymm15
    vmulps ymm3, ymm3, ymm4
    vdivps ymm3, ymm3, ymm15
    vminps ymm1, ymm1, ymm14
    vminps ymm2, ymm2, ymm14
    vminps ymm3, ymm3, ymm14
    vcvtps2ph xmm1, ymm1, 3
    vcvtps2ph xmm2, ymm2, 3
    vcvtps2ph xmm3, ymm3, 3
    vpunpcklwd xmm4, xmm1, xmm2
    vpunpckhwd xmm5, xmm1, xmm2
    vpunpcklwd xmm6, xmm3, xmm12
    vpunpckhwd xmm7, xmm3, xmm12
    vpunpckldq xmm0, xmm4, xmm6
    vpunpckhdq xmm1, xmm4, xmm6
    vpunpckldq xmm2, xmm5, xmm7
    vpunpckhdq xmm3, xmm5, xmm7
    vmovdqu [r8], xmm0
    vmovdqu [r8 + 16], xmm1
    vmovdqu [r8 + 32], xmm2
    vmovdqu [r8 + 48], xmm3
    add r8, 64
    add rax, 8
    cmp rax, r9
    jb 2b
    vzeroupper
9:  ret
