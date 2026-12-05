// To compile, run gcc -nostdlib -m32 -static -o d5 d5.S.
#include <sys/syscall.h>

  .intel_syntax noprefix

  .bss
  .set BTNS_CAP, 256
btns: .space BTNS_CAP // input buffer.

  .data
  .set NVALS, 10000
  .set INF, 0xff
dist: .space NVALS, INF

  .text
div10: // eax=num in [0, 163840); eax=num/10.
  // See Theorem 4.2 in T. Granlund and P. Montgomery's
  // "Division by Invariant Integers using Multiplication".
  shr eax, 1
  imul eax, 0xcccd
  shr eax, 18
  ret

divmod10: // eax=num in [0, 2^26); eax=num/10, ecx=num%10.
  // See Theorem 1 in D. Lemire et al.'s "Faster Remainder
  // by Direct Computation".
  imul ecx, eax, 0xcccccd
  and ecx, 0x7ffffff
  lea ecx, [4*ecx+ecx]
  shr ecx, 26
  sub eax, ecx
  shr eax, 1
  imul eax, eax, 0xcccccccd
  ret

exec: // edi->'[', esi=val; edi->byte after ']', eax=new val; preserves esi, edx.
  mov al, [edi+1]
  cmp al, '*'
  je .Lexec_mul
  cmp al, '/'
  je .Lexec_div
  cmp al, 'o'
  je .Lexec_oct
  cmp al, 'b'
  je .Lexec_bksp
  cmp byte ptr [edi+2], '-'
  je .Lexec_repl
.Lexec_append: // [A]
  movzx ecx, byte ptr [edi+1]
  sub ecx, '0'
  lea eax, [4*esi+esi]
  lea eax, [2*eax+ecx] // 10*esi+ecx.
  add edi, 3
  ret
.Lexec_mul: // [*A]
  movzx eax, byte ptr [edi+2]
  sub eax, '0'
  imul eax, esi
  add edi, 4
  ret
.Lexec_div: // [/A]
  push edx
  xor edx, edx
  mov eax, esi
  movzx ecx, byte ptr [edi+2]
  sub ecx, '0'
  div ecx
  pop edx
  add edi, 4
  ret
.Lexec_repl: // [A->B]
  movzx ebx, byte ptr [edi+1]
  movzx ebp, byte ptr [edi+4]
  sub ebp, ebx // B-A.
  sub ebx, '0' // A.
  mov eax, esi
  push esi
.Lexec_repl_loop:
  call divmod10 // eax=eax/10, ecx=eax%10.
  cmp ecx, ebx
  mov ecx, 0 // preserves flags.
  cmove ecx, ebp
  add esi, ecx // correct if necessary.
  lea ebp, [4*ebp+ebp]
  add ebp, ebp // 10*ebp.
  test eax, eax
  jnz .Lexec_repl_loop
  mov eax, esi
  pop esi
  add edi, 6
  ret
.Lexec_oct: // [oct], assuming 27-bit esi.
  xor eax, eax
  mov ecx, 24
.Lexec_oct_loop:
  mov ebx, esi
  shr ebx, ecx
  and ebx, 0x7
  lea eax, [4*eax+eax]
  lea eax, [2*eax+ebx] // 10*eax+digit.
  sub ecx, 3
  jge .Lexec_oct_loop
  add edi, 5
  ret
.Lexec_bksp: // [bksp]
  mov eax, esi
  call div10
  add edi, 6
  ret

visit: // eax=value, edx=depth; preserves edi, esi, edx.
  cmp eax, NVALS
  jae .Lvisit_done
  cmp byte ptr [dist+eax], dl
  jbe .Lvisit_done
  mov byte ptr [dist+eax], dl
  inc edx
  push edi
  mov edi, offset btns
  push esi
  mov esi, eax
.Lvisit_loop:
  call exec   // edi->'[', esi=val; eax=new val.
  call visit
  inc edi
  cmp byte ptr [edi-1], ' '
  je .Lvisit_loop
  pop esi
  pop edi
  dec edx
.Lvisit_done:
  ret

sum_seen: // eax=sum of 3-reachable, edi=sum of reachable.
  xor eax, eax
  xor edi, edi
  mov ecx, NVALS-1
.Lsum_loop:
  movzx esi, byte ptr [dist+ecx]
  xor edx, edx
  cmp esi, 3
  cmovbe edx, ecx
  add eax, edx
  xor edx, edx
  cmp esi, INF
  cmovne edx, ecx
  add edi, edx
  dec ecx
  jge .Lsum_loop
  ret

print_num: // eax=num; preserves edi.
  mov esi, esp
  dec esp
  mov byte ptr [esp], '\n'
.Lprint_num_loop:
  call divmod10 // eax=eax/10, ecx=eax%10.
  add cl, '0'
  dec esp
  mov [esp], cl
  test eax, eax
  jnz .Lprint_num_loop
  mov eax, SYS_write
  mov ebx, 1 // stdout.
  mov ecx, esp
  mov edx, esi
  sub edx, esp // size.
  int 0x80
  mov esp, esi
  ret

  .globl _start
_start:
  mov eax, SYS_read
  mov ebx, 0 // stdin.
  mov ecx, offset btns
  mov edx, BTNS_CAP
  int 0x80

  xor eax, eax
  xor edx, edx
  call visit

  call sum_seen
  call print_num
  mov eax, edi
  call print_num

  mov eax, SYS_exit
  xor ebx, ebx
  int 0x80
