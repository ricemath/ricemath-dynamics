package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use version    ();
use Carp       qw(croak);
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
sub generated {
    my ($name) = @_;
    return 1 if $name =~ m{\A(?:MY)?META[.]}xms;
    return 1 if $name =~ m{\Ablib/}xms;
    return 1 if $name =~ m{\A(?:Makefile|Makefile[.]old|pm_to_blib)\z}xms;
    return 0;
}
my @manifest = sort grep { length && !generated($_) } split /\n/xms, read_text("$dist/MANIFEST");
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist/\E}{}xms;
            push @files, $name if !generated($name);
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
ok( version::is_strict($Math::RiceMath::Dynamics::VERSION), 'version is strict' );
if ( -f "$dist/../Cargo.toml" ) {
    my ($version) = read_text("$dist/../Cargo.toml") =~ /^version\s*=\s*"([^"]+)"/xms;
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl = $Math::RiceMath::Dynamics::VERSION ) =~ s/\Av//xms;
    is( $perl, $version, 'Perl and Cargo versions agree' );
}

my $workflow_path = "$dist/../.github/workflows/cpan.yml";
if ( -f $workflow_path ) {
    # Given the CPAN workflow, when checked in the repo, then release paths are safe.
    my $workflow = read_text($workflow_path);
    like(
        $workflow,
        qr/^\s*tags:\s*\['v\*',\s*'perl-v\*'\]/xm,
        'workflow triggers on both release tag forms'
    );
    like( $workflow, qr/^\s*workflow_dispatch:\s*$/xm,
        'workflow supports manual test runs' );
    like( $workflow, qr/^\s*environment:\s*cpan\s*$/xm,
        'publish uses the cpan environment' );
    like(
        $workflow,
        qr{fastapi[.]metacpan[.]org/v1/release/Math-RiceMath-Dynamics-}x,
        'publish checks MetaCPAN for duplicates'
    );
    my $publish_if = qr/^\s*if:\s*github[.]event_name\s*==\s*'push'/xm;
    like( $workflow, $publish_if, 'publish requires a push event' );
    like( $workflow, qr/startsWith\(github[.]ref,\s*'refs\/tags\/v'\)/x,
        'publish accepts v tags' );
    like( $workflow, qr/startsWith\(github[.]ref,\s*'refs\/tags\/perl-v'\)/x,
        'publish accepts perl-v tags' );
    like( $workflow, qr/^\s*run:\s*cpan-upload\b/xm,
        'tag publish uploads with cpan-upload' );
}

done_testing;

1;
