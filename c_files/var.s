	.global _main
_main:
	pushq	%rbp
	movq	%rsp, %rbp
	subq	$12, %rsp
	movl	$2, -4(%rbp)
	movl	-8(%rbp), %r10d
	movl	%r10d, -12(%rbp)
	movl	-4(%rbp), %r10d
	addl	%r10d, -12(%rbp)
	movl	-12(%rbp), %eax
	movq	%rbp, %rsp
	popq	%rbp
	ret

	movl	$0, %eax
	movq	%rbp, %rsp
	popq	%rbp
	ret
