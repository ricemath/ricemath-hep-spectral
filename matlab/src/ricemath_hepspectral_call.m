function out = ricemath_hepspectral_call(name, varargin)
    % RICEMATH_HEPSPECTRAL_CALL Call one C export through the MEX gateway.
    %   out = ricemath_hepspectral_call(name, arg1, arg2, ...)
    %
    %   Checks that each argument is a real numeric array. A single argument
    %   selects the _f32 export. The gateway applies the C library; this file
    %   does no arithmetic.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    use_single = false;
    for k = 1:numel(varargin)
        a = varargin{k};
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
            error('ricemath:hepspectral:invalid', 'argument %d must be a real numeric array', k);
        end
        use_single = use_single || isa(a, 'single');
        varargin{k} = full(double(a));
    end
    if use_single
        name = [name '_f32'];
    end
    out = ricemath_hepspectral_mex(name, varargin{:});
end
