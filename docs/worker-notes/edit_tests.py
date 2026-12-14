import sys


def sub(p, a, b):
    s = open(p).read()
    assert a in s, (p, a)
    open(p, 'w').write(s.replace(a, b, 1))


p = 'perl/t/00-dist.t'
sub(p, 'my @manifest = sort grep {length} split /\\n/xms, read_text("$dist/MANIFEST");',
    'sub generated {\n'
    '    my ($name) = @_;\n'
    '    return $name =~ m{\\A(?:META[.](?:yml|json)|MYMETA[.].*|Makefile(?:[.]old)?|pm_to_blib|blib/.*)\\z}xms;\n'
    '}\n'
    'my @manifest = sort grep { length && !generated($_) } split /\\n/xms, read_text("$dist/MANIFEST");')
sub(p, '            push @files, $name;', '            push @files, $name if !generated($name);')
sub(p, '''my ($version) = read_text("$dist/../Cargo.toml") =~ /^version\\s*=\\s*"([^"]+)"/xms;
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Dynamics::VERSION, $version, 'Perl and Cargo versions agree' );''',
    '''ok( version::is_strict($Math::RiceMath::Dynamics::VERSION), 'version is strict' );
if ( -f "$dist/../Cargo.toml" ) {
    my ($version) = read_text("$dist/../Cargo.toml") =~ /^version\\s*=\\s*"([^"]+)"/xms;
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl = $Math::RiceMath::Dynamics::VERSION ) =~ s/\\Av//xms;
    is( $perl, $version, 'Perl and Cargo versions agree' );
}''')
sub(p, 'use Test2::V0;', 'use Test2::V0;\nuse version ();')
for p in ['perl/t/20-docs.t', 'perl/t/21-dist.t']:
    sub(p, 'my $dist = abs_path("$Bin/..");',
        'my $dist = abs_path("$Bin/..");\n'
        'plan( skip_all => \'repository checkout required\' ) if !-e "$dist/../.git";')
sub('perl/t/21-dist.t',
    "glob 'Math-RiceMath-Dynamics-*.tar.gz';\nis( scalar @tarballs, 1, 'make dist produced one tarball' );",
    "glob 'Math-RiceMath-Dynamics-*.tar.gz';\n"
    "is( \\@tarballs, ['Math-RiceMath-Dynamics-v0.1.1.tar.gz'], 'make dist produced the v0.1.1 tarball' );")
sub('perl/t/10-replay.t', '# Given no results path',
    "# Given a tarball outside a clone and no results path, when run, then skip.\n"
    "plan( skip_all => 'repository checkout or RICEMATH_DYNAMICS_RESULTS required' )\n"
    "    if !-e \"$Bin/../../.git\" && !defined $ENV{RICEMATH_DYNAMICS_RESULTS};\n\n"
    '# Given no results path')
