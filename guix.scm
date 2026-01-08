(use-modules (guix gexp)
             (guix packages)
             (guix import crate)
             (guix git-download)
             ((guix licenses)
              #:prefix license:)
             (guix build-system cargo)
             (gnu packages)
             (gnu packages tls)
             (gnu packages pkg-config))

(define %source-dir
  (dirname (current-filename)))

(define-public cargo-sonar
  (package
    (name "cargo-sonar")
    (version "dev")
    (source
     (local-file %source-dir
                 #:recursive? #t
                 #:select? (git-predicate %source-dir)))
    (build-system cargo-build-system)
    (native-inputs (list pkg-config))
    (inputs (cons* openssl
                   (cargo-inputs-from-lockfile "Cargo.lock")))
    (arguments
     `(#:install-source? #f
       #:tests? #t))
    (home-page "https://gitlab.com/woshilapin/cargo-sonar")
    (synopsis "")
    (description "")
    (license license:agpl3+)))

cargo-sonar
