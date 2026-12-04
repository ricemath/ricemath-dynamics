package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use FindBin                  qw($Bin);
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
    my $error = dies { Math::RiceMath::Dynamics::rayleigh_ratio( 1, 1, 2 ) };
    isa_ok( $error, ['Math::RiceMath::Dynamics::Error::LibraryNotFound'] );
    like( "$error", qr/missing-library.*target\/release/xms, 'loader describes both locations' );
}
sub take       { my ( $a, $n ) = @_; return [ splice @{$a}, 0, $n ] }
sub system_arg { my ($a) = @_; return { omega => shift @{$a}, zeta => shift @{$a} } }
sub zeros      { my ($n) = @_; return [ (0) x $n ] }

sub history_args {
    my ( $id, $a ) = @_;
    my $sys  = system_arg($a);
    my $head = take( $a, $id == 13 || $id == 14 ? 3 : 1 );
    my @init = $id == 1 || $id == 13 || $id == 17 ? ( take( $a, 2 ) ) : ();
    my @out  = $id == 18 ? () : ( zeros( ( $id == 14 || $id == 19 ? 4 : 3 ) * @{$a} ) );
    return ( [ $sys, @{$head}, $a, @init, @out ], \@out, [] );
}

sub matrix_args {
    my ( $id, $a ) = @_;
    my $head   = $id == 6 ? take( $a, 2 ) : [];
    my $n      = shift @{$a};
    my $first  = take( $a, $n * $n );
    my $second = take( $a, $n * $n );
    my @out    = ( zeros( $id == 6 || $id == 7 ? $n * $n : $n ) );
    my @args;
    if    ( $id == 6 ) { @args = ( @{$head}, $first, $second, $n, @out ) }
    elsif ( $id == 12 ) {
        push @out, zeros( $n * $n );
        @args = ( $first, $second, $n, @out, zeros( 3 * $n * $n ) );
    }
    else {
        my $w = take( $a, $n );
        @args = ( $first, $second, $w );
        push @args, $a if $id == 7;
        push @args, $n;
        push @args, zeros( $n * $n ) if $id == 7;
        push @args, @out;
    }
    return ( \@args, \@out, [] );
}

sub mdof_args {
    my ( $id, $a ) = @_;
    my $n  = shift @{$a};
    my $dt = shift @{$a};
    my %m;
    for my $key (qw(m c k)) { $m{$key} = take( $a, $n * $n ) }
    my $init = [ take( $a, $n ), take( $a, $n ) ];
    my $out  = zeros( 3 * @{$a} );
    return ( [ \%m, $n, $dt, $a, $init, zeros( 2 * $n * $n + 2 * $n ), $out ], [$out], [] );
}

sub spectrum_args {
    my ( $id, $a ) = @_;
    my ( $dt, $z, $np ) = @{ take( $a, 3 ) };
    my $periods = take( $a, $np );
    my $out     = zeros( 2 * $np );
    return ( [ $a, $dt, $z, $periods, $out ], [$out], [] );
}

sub adapt {
    my ( $id, $a ) = @_;
    my %adapters = ( map { $_ => \&history_args } ( 1, 13, 14, 17, 18, 19 ) );
    @adapters{ 6, 7, 8, 12, 16, 20 } = ( ( \&matrix_args ) x 4, \&mdof_args, \&spectrum_args );
    return $adapters{$id}->( $id, $a ) if exists $adapters{$id};
    my %fields = (
        0  => [qw(u v a)],
        2  => [qw(a0 a1)],
        9  => [qw(rd phase rv ra tr)],
        10 => [qw(r_peak rd_peak)]
    );
    my @args = $id == 0 ? ( system_arg($a), @{$a} ) : @{$a};
    return ( \@args, [], $fields{$id} // [] );
}

# Given direct Rust results from one gate run, when both precisions run, then bits agree.
# This stream is made by wasm/examples/fixture_results.rs, calling the Rust core.
my $path = $ENV{RICEMATH_DYNAMICS_RESULTS} // "$Bin/../../target/perl/fixture_results.tsv";
my %seen;

sub check_row {
    my ($line) = @_;
    chomp $line;
    my ( $tag, $precision, $id, $label, $input, $expected, $status ) = split /\t/xms, $line;
    return if $tag ne 'R' || $id > 20 || $status || ( $seen{"$id:$precision"} // 0 ) >= 2;
    my @a = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $input;
    my ( $args, $out, $fields ) = adapt( $id, \@a );
    my $function
        = Math::RiceMath::Dynamics->can( $names[$id] . ( $precision eq 'f32' ? '_f32' : q{} ) );
    my $value = $function->( @{$args} );
    my @got   = @{$out} ? map { @{$_} } @{$out} : @{$fields} ? @{$value}{ @{$fields} } : ($value);
    my @want  = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $expected;
    my $pack  = $precision eq 'f32' ? 'f*' : 'd*';
    is( pack( $pack, @got ), pack( $pack, @want ), "$names[$id] $precision Rust bits: $label" );
    ++$seen{"$id:$precision"};
    return;
}

sub replay {
    open my $results, '<', $path or croak "Cannot open Rust results $path: $!";
    while ( my $line = <$results> ) { check_row($line) }
    close $results or croak "Cannot close $path: $!";
    return;
}
replay();

# Work counts at n=1: independently evaluated by the Rust helpers in a native run.
for my $id ( 11, 15 ) {
    for my $precision (qw(f64 f32)) {
        my $f
            = Math::RiceMath::Dynamics->can( $names[$id] . ( $precision eq 'f32' ? '_f32' : q{} ) );
        is( $f->(1), $id == 11 ? 3 : 4, "$names[$id] second input" );
        ++$seen{"$id:$precision"};
    }
}
for my $id ( 0 .. 20 ) {
    for my $precision (qw(f64 f32)) {
        is( $seen{"$id:$precision"}, 2, "$names[$id] $precision has two valid inputs" );
    }
}

# Given invalid inputs in each module, when called, then C classes and details survive.
sub errors {
    for my $case (
        [   'free_response', [ { omega => 0, zeta => 0 }, 1, 0, 0 ], 'InvalidInput', 257, 'omega',
            0
        ],
        [   'central_difference', [ { omega => 2, zeta => 0 }, 2, [0], [ 0, 0 ], [ 0, 0, 0 ] ],
            'Unstable', 2, q{}, undef
        ],
        [ 'rayleigh_ratio',    [ 1, 1, 0 ],                 'InvalidInput', 769,      'omega', 2 ],
        [ 'harmonic_response', [ -1, 1 ],                   'InvalidInput', 257,      'zeta',  0 ],
        [ 'modes', [ [1], [-1], 1, [0], [0], [ 0, 0, 0 ] ], 'NotPositiveDefinite', 3, q{}, undef ],
        [   'newmark', [ { omega => 2, zeta => 0 }, 0.5, 0.25, 0, [0], [ 0, 0 ], [ 0, 0, 0 ] ],
            'InvalidInput', 1025, 'dt', 3
        ],
        [ 'piecewise_peak', [ { omega => 2, zeta => 0 }, 0, [0] ], 'InvalidInput', 513, 'dt', 1 ]
        )
    {
        my ( $name, $args, $kind, $status, $field, $position ) = @{$case};
        for my $suffix ( q{}, '_f32' ) {
            my $f = Math::RiceMath::Dynamics->can("$name$suffix");
            my $e = dies { $f->( @{$args} ) };
            isa_ok( $e, ["Math::RiceMath::Dynamics::Error::$kind"] );
            is( [ $e->status, $e->field, $e->position ],
                [ $status,    $field,    $position ],
                "$name C detail"
            );
            is( $e->expected_value, 1, 'unstable limit' )     if $kind eq 'Unstable';
            is( $e->index,          0, 'nonpositive column' ) if $kind eq 'NotPositiveDefinite';
            ok( length("$e"), 'error stringifies' );
        }
    }
    return;
}
errors();
open my $pod, '<', "$Bin/../lib/Math/RiceMath/Dynamics.pm" or croak "Cannot open POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "Cannot close POD: $!";
for my $name (@Math::RiceMath::Dynamics::EXPORT_OK) {
    ( my $base = $name ) =~ s/_f32\z//xms;
    like( $text, qr/=head2\s+\Q$base\E\(/xms, "$name has POD (including documented f32 twin)" );
}
done_testing;
1;
