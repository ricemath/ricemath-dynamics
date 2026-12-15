package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp       qw(croak);
use Cwd        qw(abs_path);
use File::Find qw(find);
use FindBin    qw($Bin);
use Pod::Checker;
use Math::RiceMath::Dynamics ();

my $dist = abs_path("$Bin/..");

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$handle> };
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

# Given every module, when Pod::Checker parses it, then errors and warnings are zero.
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f && /[.]pm\z/xms;
        },
    },
    "$dist/lib",
);
ok( scalar @modules, 'distribution has Perl modules' );
for my $path ( sort @modules ) {
    my $messages = q{};
    open my $diagnostic, '>', \$messages or croak "Cannot capture POD diagnostics: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $diagnostic );
    close $diagnostic or croak "Cannot close POD diagnostics: $!";
    is( $checker->num_errors,   0, "$path has no POD errors" )   or diag $messages;
    is( $checker->num_warnings, 0, "$path has no POD warnings" ) or diag $messages;
}

my $module = read_text("$dist/lib/Math/RiceMath/Dynamics.pm");
my ( undef, $pod ) = split /^__END__\n/xms, $module, 2;
$pod //= q{};

# Given the main POD, when headings and exports are checked, then coverage is complete.
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO', 'SUPPORT', 'AUTHOR', 'COPYRIGHT AND LICENSE',
);
my @headings = $pod =~ /^=head1[ ]([^\n]+)$/gxms;
is( \@headings, \@required, 'all 13 CPAN sections appear in order' );
like( $pod, qr{https://justanyone[.]com}xms, 'POD links to the author home page' );
for my $name (@Math::RiceMath::Dynamics::EXPORT_OK) {
    my ($body) = $pod =~ /^=head2[ ]\Q$name\E\n(.*?)(?=^=head[12]|^=cut|\z)/xms;
    like( $body // q{}, qr/\S/xms, "$name has a non-empty function section" );
}

# Given the SYNOPSIS, when run with this Perl and library, then it prints calculation results.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1|\z)/xms;
my ($block)    = ( $synopsis // q{} ) =~ /\n((?:[ ]{4}[^\n]*\n|\n)+)/xms;
my @code       = ( $block // q{} ) =~ /^[ ]{4}([^\n]*)$/gxms;
my $script     = join "\n", @code;
like( $script, qr/use[ ]strict;/xms,                         'SYNOPSIS enables strict' );
like( $script, qr/use[ ]warnings;/xms,                       'SYNOPSIS enables warnings' );
like( $script, qr/use[ ]Math::RiceMath::Dynamics[ ]qw\(/xms, 'SYNOPSIS imports functions' );
unlike( $script, qr/\$VERSION|::VERSION/xms, 'SYNOPSIS calculates rather than prints VERSION' );
my $native = eval { Math::RiceMath::Dynamics::FFI::find_library() };
my $error  = $@;
my $bare
    = !$native
    && !length( $ENV{RICEMATH_DYNAMICS_LIB} // q{} )
    && ref $error
    && $error->isa('Math::RiceMath::Dynamics::Error::LibraryNotFound');
ok( $native || $bare, 'library lookup succeeds or reports a bare machine' ) or diag "$error";
SKIP: {
    skip 'native library is not installed on this machine', 2 if $bare;
    open my $child, '-|', $^X, "-I$dist/lib", '-e', $script
        or croak "Cannot run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$child> };
    ok( close($child), 'extracted SYNOPSIS exits successfully' );
    like( $output // q{}, qr/\S/xms, 'SYNOPSIS prints results' );
}

# Given Changes, when its release headings are read, then the current version is present.
ok( -f "$dist/Changes", 'Changes is included in the distribution' );
( my $version = $Math::RiceMath::Dynamics::VERSION ) =~ s/\Av//xms;
like( read_text("$dist/Changes"), qr/^v?\Q$version\E[ ]*$/xms, 'Changes names this version' );

done_testing;

1;
