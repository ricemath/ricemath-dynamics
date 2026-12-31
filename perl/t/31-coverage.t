package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp                     qw(croak);
use FindBin                  qw($Bin);
use Math::RiceMath::Dynamics ();

# Given the C header, when each function is looked up in the module, then the test fails and names the missing one.
my $header_path = "$Bin/../../capi/include/ricemath_dynamics.h";
plan( skip_all => 'repository checkout required' ) if !-e $header_path;

# Names of the C header that have no function here, each with its reason.
my %exception = (
    sdof_new   => 'a system is a hash with omega and zeta, so there is no constructor',
    error_kind => 'a helper of the C error record: errors are exception objects',
);
for my $base (qw(rayleigh_ratio_batch cqc_correlation_batch)) {
    for my $suffix ( q{}, qw(_ratio _i64) ) {
        $exception{ $base . $suffix } = 'the forms of this language come with its own task';
    }
}
open my $fh, '<', $header_path or croak "header: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "header: $!";
my @wanted = grep { !/_f32\z/xms } $text =~ /^(?:int32_t|size_t)\s+rm_dynamics_(\w+)\(/gxms;
ok( @wanted > 40, 'the header lists the functions' );
my %have    = map  { $_ => 1 } @Math::RiceMath::Dynamics::EXPORT_OK;
my @missing = grep { !$have{$_} && !$exception{$_} } @wanted;
is( \@missing, [], 'every function of the C header is in the module or has a reason' );

for my $name ( sort keys %exception ) {
    ok( ( scalar grep { $_ eq $name } @wanted ) && !$have{$name} && length $exception{$name} > 10,
        "$name: exception is current" );
}

done_testing;

1;
