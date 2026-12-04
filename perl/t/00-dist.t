package Math::RiceMath::Dynamics::Test::Dist;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Cwd        qw(abs_path);
use File::Find qw(find);
use FindBin    qw($Bin);

my $dist = abs_path("$Bin/..");

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$handle> };
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

# Given the dist, when its manifest is read, then both file lists agree.
my @manifest = sort grep {length} split /\n/xms, read_text("$dist/MANIFEST");
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist/\E}{}xms;
            push @files, $name;
        },
    },
    $dist,
);
is( \@manifest, [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $name (@manifest) {
    ok( -f "$dist/$name", "MANIFEST file exists: $name" );
}

# Given the crate version, when the module loads, then its version matches.
require Math::RiceMath::Dynamics;
pass('Math::RiceMath::Dynamics loads');
my ($version) = read_text("$dist/../Cargo.toml") =~ /^version\s*=\s*"([^"]+)"/xms;
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Dynamics::VERSION, $version, 'Perl and Cargo versions agree' );

done_testing;

1;
