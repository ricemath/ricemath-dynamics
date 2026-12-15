function test_pkg()
    % TEST_PKG Octave test that builds, installs and loads the package (run by run_tests.m).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    error('test_pkg holds test blocks only; run it through run_tests.m');
end

%!test
%! here = fileparts(mfilename('fullpath'));
%! root = fileparts(here);
%! addpath(fullfile(root, 'pkg'));
%! mex_file = which('ricemath_dynamics_mex');
%! assert(~isempty(mex_file));
%! work = tempname();
%! prefix = fullfile(work, 'prefix');
%! cleanup = onCleanup(@() rmdir(work, 's'));
%! mkdir(work);
%! mkdir(prefix);
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file') == 2);
%! old_prefix = pkg('prefix');
%! [old_prefix_dir, old_arch] = pkg('prefix');
%! restore = onCleanup(@() pkg('prefix', old_prefix_dir, old_arch));
%! pkg('prefix', prefix, prefix);
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', '-nodeps', tarball);
%! pkg('load', 'ricemath-dynamics');
%! out = ricemath.dynamics.resonance_peak(0.1);
%! assert(size(out), [1 2]);
%! pkg('unload', 'ricemath-dynamics');
%! pkg('uninstall', 'ricemath-dynamics');
