package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use FindBin qw($Bin);
use Math::RiceMath::Dynamics ();

# Given the public API, when loaded, then every requested precision is exported.
my @names = qw(free_response central_difference rayleigh_coefficients rayleigh_ratio
    zeta_from_decay zeta_from_half_power rayleigh_damping_matrix modal_damping_matrix
    modal_damping_ratios harmonic_response resonance_peak modes_work_len modes newmark
    newmark_bilinear newmark_mdof_work_len newmark_mdof piecewise_exact piecewise_peak
    energy_history input_energy_spectrum);
for my $name (@names) {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Dynamics->can("$name$suffix"), "$name$suffix exists" );
    }
}

# Given no library at the override, when called, then the loader names both paths.
{
    local $ENV{RICEMATH_DYNAMICS_LIB} = "$Bin/missing-library";
    my $error = dies { Math::RiceMath::Dynamics::rayleigh_ratio(1, 1, 2) };
    isa_ok($error, ['Math::RiceMath::Dynamics::Error::LibraryNotFound']);
    like("$error", qr/missing-library.*target\/release/xms, 'loader describes both locations');
}
sub take { my ($a, $n) = @_; return [splice @{$a}, 0, $n] }
sub system_arg { my ($a) = @_; return {omega => shift @{$a}, zeta => shift @{$a}} }
sub zeros { return [(0) x $_[0]] }
sub adapt {
    my ($id, $a) = @_;
    my (@args, @out, @fields);
    if ($id == 0) { @args = (system_arg($a), @{$a}); @fields = qw(u v a) }
    elsif ($id == 2) { @args = @{$a}; @fields = qw(a0 a1) }
    elsif ($id == 9) { @args = @{$a}; @fields = qw(rd phase rv ra tr) }
    elsif ($id == 10) { @args = @{$a}; @fields = qw(r_peak rd_peak) }
    elsif ($id == 1 || $id == 13 || $id == 17) {
        my $sys = system_arg($a); my $head = take($a, $id == 13 ? 3 : 1);
        my $init = take($a, 2); @out = (zeros(3 * @{$a}));
        @args = ($sys, @{$head}, $a, $init, @out);
    } elsif ($id == 14 || $id == 18 || $id == 19) {
        my $sys = system_arg($a); my $head = take($a, $id == 14 ? 3 : 1);
        @out = (zeros(4 * @{$a})) if $id != 18;
        @args = ($sys, @{$head}, $a, @out);
    } elsif ($id == 6) {
        my $head = take($a, 2); my $n = shift @{$a}; my $m = take($a, $n*$n);
        @out = (zeros($n*$n)); @args = (@{$head}, $m, $a, $n, @out);
    } elsif ($id == 7 || $id == 8 || $id == 12) {
        my $n = shift @{$a}; my $first = take($a, $n*$n); my $phi = take($a, $n*$n);
        @out = (zeros($n));
        if ($id == 12) { push @out, zeros($n*$n); @args = ($first, $phi, $n, @out, zeros(3*$n*$n)) }
        else { my $w = take($a, $n); @args = ($first, $phi, $w);
            if ($id == 7) { @out = (zeros($n*$n)); push @args, $a, $n, zeros($n*$n), @out }
            else { push @args, $n, @out }
        }
    } elsif ($id == 16) {
        my $n = shift @{$a}; my $dt = shift @{$a}; my %m;
        for my $key (qw(m c k)) { $m{$key} = take($a, $n*$n) }
        my $init = [take($a, $n), take($a, $n)]; @out = (zeros(3*@{$a}));
        @args = (\%m, $n, $dt, $a, $init, zeros(2*$n*$n+2*$n), @out);
    } elsif ($id == 20) {
        my ($dt, $z, $np) = @{take($a, 3)}; my $periods = take($a, $np);
        @out = (zeros(2*$np)); @args = ($a, $dt, $z, $periods, @out);
    } else { @args = @{$a} }
    return (\@args, \@out, \@fields);
}
# Given direct Rust results from one gate run, when both precisions run, then bits agree.
# This stream is made by wasm/examples/fixture_results.rs, calling the Rust core.
my $path = $ENV{RICEMATH_DYNAMICS_RESULTS} // "$Bin/../../target/perl/fixture_results.tsv";
open my $results, '<', $path or croak "Cannot open Rust results $path: $!";
my %seen;
while (my $line = <$results>) {
    chomp $line;
    my ($tag, $precision, $id, $label, $input, $expected, $status) = split /\t/xms, $line;
    next if $tag ne 'R' || $id > 20 || $status || ($seen{"$id:$precision"} // 0) >= 2;
    my @a = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $input;
    my ($args, $out, $fields) = adapt($id, \@a);
    my $function = Math::RiceMath::Dynamics->can($names[$id] . ($precision eq 'f32' ? '_f32' : q{}));
    my $value = $function->(@{$args});
    my @got = @{$out} ? map { @{$_} } @{$out} : @{$fields} ? @{$value}{@{$fields}} : ($value);
    my @want = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $expected;
    my $pack = $precision eq 'f32' ? 'f*' : 'd*';
    is(pack($pack, @got), pack($pack, @want), "$names[$id] $precision Rust bits: $label");
    ++$seen{"$id:$precision"};
}
close $results or croak "Cannot close $path: $!";
for my $id (0 .. 20) { for my $precision (qw(f64 f32)) {
    is($seen{"$id:$precision"}, 2, "$names[$id] $precision has two valid inputs");
} }
# Given invalid inputs in each module, when called, then C classes and details survive.
for my $case (
    ['free_response', [{omega=>0,zeta=>0}, 1, 0, 0], 'InvalidInput', 257, 'omega', 0],
    ['central_difference', [{omega=>2,zeta=>0}, 2, [0], [0,0], [0,0,0]], 'Unstable', 2, q{}, undef],
    ['rayleigh_ratio', [1,1,0], 'InvalidInput', 769, 'omega', 2],
    ['harmonic_response', [-1,1], 'InvalidInput', 257, 'zeta', 0],
    ['modes', [[1],[-1],1,[0],[0],[0,0,0]], 'NotPositiveDefinite', 3, q{}, undef],
    ['newmark', [{omega=>2,zeta=>0},0.5,0.25,0,[0],[0,0],[0,0,0]], 'InvalidInput', 1025, 'dt', 3],
    ['piecewise_peak', [{omega=>2,zeta=>0},0,[0]], 'InvalidInput', 513, 'dt', 1]) {
    my ($name, $args, $kind, $status, $field, $position) = @{$case};
    for my $suffix (q{}, '_f32') {
        my $f = Math::RiceMath::Dynamics->can("$name$suffix"); my $e = dies { $f->(@{$args}) };
        isa_ok($e, ["Math::RiceMath::Dynamics::Error::$kind"]);
        is([$e->status, $e->field, $e->position], [$status,$field,$position], "$name C detail");
        is($e->expected_value, 1, 'unstable limit') if $kind eq 'Unstable';
        is($e->index, 0, 'nonpositive column') if $kind eq 'NotPositiveDefinite';
        ok(length("$e"), 'error stringifies');
    }
}
open my $pod, '<', "$Bin/../lib/Math/RiceMath/Dynamics.pm" or croak "Cannot open POD: $!";
my $text = do { local $/ = undef; <$pod> }; close $pod or croak "Cannot close POD: $!";
for my $name (@Math::RiceMath::Dynamics::EXPORT_OK) {
    (my $base = $name) =~ s/_f32\z//xms;
    like($text, qr/=head2\s+\Q$base\E\(/xms, "$name has POD (including documented f32 twin)");
}
done_testing;
1;
