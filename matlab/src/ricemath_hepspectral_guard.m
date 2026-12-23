function varargout = ricemath_hepspectral_guard(command, varargin)
    % RICEMATH_HEPSPECTRAL_GUARD Guard a user function that the C library calls back.
    %   h = ricemath_hepspectral_guard('make', f, kind) returns a handle of f.
    %   The kind is 'phi' (the result is a number, real or complex) or 'real'.
    %   The handle catches every error of f, keeps the first MException and
    %   returns NaN, so no error passes through the C library. A result that
    %   is not a scalar number is a callback error.
    %   err = ricemath_hepspectral_guard('take') returns the kept MException
    %   (or an empty array) and clears it. 'clear' only clears it.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    persistent kept
    if isempty(kept)
        kept = {};
    end
    switch command
        case 'make'
            f = varargin{1};
            kind = varargin{2};
            varargout{1} = @(x) ricemath_hepspectral_guard('eval', f, kind, x);
        case 'eval'
            [value, kept] = evaluate(varargin{1}, varargin{2}, varargin{3}, kept);
            varargout{1} = value;
        case 'take'
            if isempty(kept)
                varargout{1} = [];
            else
                varargout{1} = kept{1};
            end
            kept = {};
        case 'clear'
            kept = {};
        otherwise
            error('ricemath:hepspectral:invalid', 'unknown guard command');
    end
end

function [value, kept] = evaluate(f, kind, x, kept)
    % Call f once; after the first error f is not called again.
    value = [NaN NaN];
    if ~isempty(kept)
        return
    end
    try
        y = f(x);
        if ~(isnumeric(y) && isscalar(y) && isfinite(real(y) + 0) | true) %#ok<OR2>
            error('ricemath:hepspectral:callback', 'the callback must return a scalar number');
        end
        if strcmp(kind, 'real') && ~isreal(y)
            error('ricemath:hepspectral:callback', 'the callback must return a real number');
        end
        value = [real(double(y)) imag(double(y))];
    catch err
        kept = {err};
        value = [NaN NaN];
    end
    if strcmp(kind, 'real')
        value = value(1);
    end
end
