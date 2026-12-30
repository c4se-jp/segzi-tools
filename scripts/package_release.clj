#!/usr/bin/env bb
(ns package-release
  "檢證済みの segzify と利用ライセンスを配布アーカイブにまとめる。"
  (:require
    [babashka.fs :as fs]
    [cheshire.core :as json]
    [clojure.java.shell :as shell]
    [clojure.string :as str])
  (:import
    (java.util.zip
      ZipFile)))


(def repository-root (fs/absolutize (fs/parent (fs/parent *file*))))


(defn run-command!
  [& args]
  (let [{:keys [exit out err]} (apply shell/sh (map str args))]
    (when-not (zero? exit)
      (throw (ex-info (str "Command failed: " (first args) "\n" err) {:args args :exit exit})))
    (str/trim out)))


(defn cargo-metadata
  [target]
  (json/parse-string
    (run-command! "cargo" "metadata" "--format-version" "1" "--locked" "--filter-platform" target)))


(defn transitive-runtime-dependencies
  [{:keys [packages resolve]}]
  (let [packages-by-id (into {} (map (juxt #(get % "id") identity) packages))
        nodes (into {} (map (juxt #(get % "id") #(get % "deps")) (get resolve "nodes")))
        root (get resolve "root")]
    (loop [pending [root]
           seen #{root}]
      (if-let [package-id (peek pending)]
        (let [dependencies (for [dependency (get nodes package-id)
                                 :when (some #(nil? (get % "kind")) (get dependency "dep_kinds"))
                                 :let [dependency-id (get dependency "pkg")]
                                 :when (not (contains? seen dependency-id))]
                             dependency-id)]
          (recur (into (pop pending) dependencies) (into seen dependencies)))
        (map packages-by-id (disj seen root))))))


(defn notice-files
  [package]
  (let [crate (fs/parent (get package "manifest_path"))
        named-notices (filter
                        (fn [path]
                          (let [filename (str/lower-case (fs/file-name path))]
                            (some #(str/starts-with? filename %)
                                  ["license" "licence" "copying" "copyright" "notice" "unlicense"])))
                        (fs/list-dir crate))
        declared-license (when-let [license-file (get package "license_file")]
                           [(fs/path crate license-file)])
        lindera-license (when (contains? #{"lindera" "lindera-dictionary" "lindera-unidic"}
                                         (get package "name"))
                          [(fs/path repository-root "licenses/Lindera.txt")])]
    (distinct (concat named-notices declared-license lindera-license))))


(defn copy-notices!
  [metadata destination]
  (doseq [package (transitive-runtime-dependencies metadata)]
    (let [files (seq (notice-files package))
          package-dir (fs/create-dirs
                        (fs/path destination
                                 (str (get package "name") "-" (get package "version"))))]
      (when-not files
        (throw (ex-info (str "No license or notice files found for " (get package "id"))
                        {:package (get package "id")})))
      (doseq [file files]
        (fs/copy file (fs/path package-dir (fs/file-name file))))))
  (let [sysroot (run-command! "rustc" "--print" "sysroot")
        rust-docs (fs/path sysroot "share/doc/rust")
        rust-destination (fs/create-dirs (fs/path destination "rust"))]
    (fs/copy-tree (fs/path rust-docs "licenses") (fs/path rust-destination "licenses"))
    (fs/copy (fs/path rust-docs "COPYRIGHT-library.html")
             (fs/path rust-destination "COPYRIGHT-library.html"))))


(defn archive-contents!
  [archive windows?]
  (if windows?
    (with-open [zip (ZipFile. (str archive))]
      (let [entries (enumeration-seq (.entries zip))]
        (when-not (some #(str/ends-with? (str/replace (.getName %) "\\" "/")
                                         "/segzify.exe")
                        entries)
          (throw (ex-info "Release archive does not contain segzify.exe" {:archive archive})))))
    (let [contents (run-command! "tar" "-tzf" archive)]
      (when-not (str/includes? contents "/segzify")
        (throw (ex-info "Release archive does not contain segzify" {:archive archive}))))))


(defn package-in-directory!
  [target metadata output]
  (let [root (first (filter #(= "segzify" (get % "name")) (get metadata "packages")))
        version (get root "version")
        windows? (str/ends-with? target "windows-msvc")
        executable (if windows? "segzify.exe" "segzify")
        archive-name (str "segzify-v" version "-" target)
        binary (fs/path (get metadata "target_directory") "release" executable)
        temporary (fs/create-temp-dir {:prefix "segzify-release-" :dir (str repository-root)})]
    (try
      (let [temporary (str temporary)
            package-dir (fs/create-dirs (fs/path temporary archive-name))
            _ (fs/copy binary (fs/path package-dir executable))
            _ (doseq [file ["LICENSE" "README.md"]]
                (fs/copy (fs/path repository-root file) (fs/path package-dir file)))
            _ (copy-notices! metadata (fs/path package-dir "licenses"))
            archive (fs/path output (str archive-name (if windows? ".zip" ".tar.gz")))]
        (if windows?
          (shell/sh "powershell" "-NoProfile" "-Command"
                    (str "Compress-Archive -Path '" package-dir
                         "' -DestinationPath '" archive "'"))
          (run-command! "tar" "-czf" archive "-C" temporary archive-name))
        (archive-contents! archive windows?)
        (let [version-output (run-command! (fs/path package-dir executable) "--version")
              {:keys [exit out err]} (shell/sh (str (fs/path package-dir executable))
                                               :in "国語を学ぶ")
              conversion (str/trim out)]
          (when-not (= version-output (str "segzify " version))
            (throw (ex-info "Unexpected binary version" {:actual version-output})))
          (when-not (zero? exit)
            (throw (ex-info "Packaged binary failed to convert input" {:error err :exit exit})))
          (when-not (= conversion "國語を學ぶ")
            (throw (ex-info "Unexpected conversion result" {:actual conversion}))))
        (println archive))
      (finally
        (fs/delete-tree temporary {:force true})))))


(defn package-release!
  [target]
  (let [compiler (run-command! "rustc" "-vV")
        _ (when-not (str/includes? compiler (str "host: " target))
            (throw (ex-info (str "Expected a native build for " target) {:target target})))
        metadata (cargo-metadata target)
        output (fs/create-dirs (fs/path repository-root "dist"))]
    (package-in-directory! target metadata output)))


(when (= *file* (System/getProperty "babashka.file"))
  (package-release! (first *command-line-args*)))
