function test_pkg()
    % TEST_PKG Octave test: build the package, install it in a temporary prefix, call it.
    %   Run with test('matlab/tests/test_pkg.m'). The test writes only below tempname().
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function cleanup(dirs, old_path)
%! % Remove the temporary folders and put the search path back.
%! path(old_path);
%! for k = 1:numel(dirs)
%!   if isfolder(dirs{k})
%!     confirm_recursive_rmdir(false, 'local');
%!     rmdir(dirs{k}, 's');
%!   end
%! end
%!endfunction

%!test
%! % build_pkg, pkg install -local, pkg load, one call, uninstall.
%! old_path = path();
%! here = fileparts(which('ricemath_hepspectral_call'));
%! root = fullfile(here, '..', '..');
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! mex_file = which('ricemath_hepspectral_mex');
%! assert(~isempty(mex_file));
%! tmp = tempname();
%! prefix = [tmp '_prefix'];
%! out_dir = [tmp '_out'];
%! guard = onCleanup(@() cleanup({prefix, out_dir}, old_path));
%! mkdir(prefix);
%! tarball = build_pkg(out_dir, mex_file);
%! cargo = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(tarball, fullfile(out_dir, ['ricemath-hepspectral-' tok{1} '.tar.gz']));
%! assert(exist(tarball, 'file'), 2);
%! old_prefix = pkg('prefix');
%! old_list = pkg('list');
%! pkg('prefix', fullfile(prefix, 'user'), fullfile(prefix, 'arch'));
%! list_file = fullfile(prefix, 'octave_packages');
%! pkg('local_list', list_file);
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-hepspectral');
%! assert(ricemath.hepspectral.version(), tok{1});
%! r = ricemath.hepspectral.smear_scratch_len(8, 0.5, 1.0);
%! assert(r, 256);
%! pkg('unload', 'ricemath-hepspectral');
%! pkg('uninstall', 'ricemath-hepspectral');
%! clear guard;
%! assert(~isfolder(out_dir));
